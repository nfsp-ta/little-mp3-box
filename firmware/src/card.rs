//! The SD card on SPI0 (MISO GP4, CS GP5, SCK GP6, MOSI GP7): FAT16 or FAT32, songs and pictures
//! in the root folder (PLAN.MD section 6). Only core 1 uses it.
//!
//! The card setup is sloppy-sampler's: embedded-sdmmc over its fast SPI transfers, no CRC check on
//! the data (a bit error in a song is a click, and checking costs about a fifth of each read), and
//! a restart on every scan, so a card inserted after power-on works.

use core::fmt::Write as _;

use embassy_rp::gpio::Output;
use embassy_time::Delay;
use embedded_hal_bus::spi::ExclusiveDevice;
use embedded_sdmmc::sdcard::AcquireOpts;
use embedded_sdmmc::{
    LfnBuffer, Mode, RawDirectory, RawFile, RawVolume, SdCard, ShortFileName, TimeSource,
    Timestamp, VolumeIdx, VolumeManager,
};
use heapless::{String, Vec};
use mp3box_format::pic::{self, FRAME_BYTES};
use mp3box_format::songs::{self, Kind};
use mp3box_format::{settings, wav};

use crate::log;
use crate::sd_spi::SdSpi;

type Device = ExclusiveDevice<SdSpi, Output<'static>, Delay>;
pub type Error = embedded_sdmmc::Error<embedded_sdmmc::SdCardError>;

/// Songs beyond this are left off (sorted first, so the first ones by name are kept).
pub const MAX_SONGS: usize = 200;
/// Base names are kept to this many bytes, for sorting and for settings.txt.
const NAME_LEN: usize = 40;
/// Open at once: the song's WAV, its picture, and settings.txt.
const MAX_FILES: usize = 3;
/// Cards start in SPI mode at up to 400 kHz.
const INIT_HZ: u32 = 400_000;
/// The fastest SD cards promise in SPI mode; embassy picks the nearest clock at or below it
/// (20.8 MHz). A song needs about 44 KB/s, a small fraction of that.
const READ_HZ: u32 = 25_000_000;

pub type Name = String<NAME_LEN>;

pub struct Song {
    /// The base name, as on the card (the long name when there is one).
    pub name: Name,
    wav: ShortFileName,
    pic: Option<ShortFileName>,
}

/// There is no clock, so files written get a fixed date.
pub struct Clock;

impl TimeSource for Clock {
    fn get_timestamp(&self) -> Timestamp {
        Timestamp {
            year_since_1970: 56,
            zero_indexed_month: 0,
            zero_indexed_day: 0,
            hours: 0,
            minutes: 0,
            seconds: 0,
        }
    }
}

type Volumes = VolumeManager<SdCard<Device, Delay>, Clock, 1, MAX_FILES, 1>;

/// The open song.
struct Open {
    wav: Option<(RawFile, wav::Info)>,
    pic: Option<(RawFile, pic::Header)>,
}

pub struct Card {
    volumes: Volumes,
    mounted: Option<(RawVolume, RawDirectory)>,
    pub songs: Vec<Song, MAX_SONGS>,
    /// Pictures found while listing, before they are matched to songs. Kept here, not on core
    /// 1's stack: it is about 10 KB.
    pictures: Vec<(Name, ShortFileName), MAX_SONGS>,
    open: Open,
    /// A frame being read, before it is handed to core 0.
    pub frame: [u8; FRAME_BYTES],
}

impl Card {
    /// `cs` must start high. Nothing is sent to the card until `scan`.
    pub fn new(spi: SdSpi, cs: Output<'static>) -> Card {
        // Only fails if the CS pin can't be set, which a GPIO never does.
        let device = ExclusiveDevice::new(spi, cs, Delay).unwrap();
        let card = SdCard::new_with_options(
            device,
            Delay,
            AcquireOpts {
                use_crc: false,
                ..AcquireOpts::default()
            },
        );
        Card {
            volumes: VolumeManager::new_with_limits(card, Clock, 0),
            mounted: None,
            songs: Vec::new(),
            pictures: Vec::new(),
            open: Open {
                wav: None,
                pic: None,
            },
            frame: [0; FRAME_BYTES],
        }
    }

    /// Restarts the card and lists its songs, sorted by name. Returns settings.txt: the index of
    /// its song (0 if none), the volume, and whether the output was headphones.
    pub fn scan(&mut self) -> Result<(u16, u8, bool), Error> {
        self.unmount();
        self.restart()?;
        let volume = self.volumes.open_raw_volume(VolumeIdx(0))?;
        let root = match self.volumes.open_root_dir(volume) {
            Ok(root) => root,
            Err(e) => {
                let _ = self.volumes.close_volume(volume);
                return Err(e);
            }
        };
        self.mounted = Some((volume, root));
        self.list(root)?;

        let mut text = [0u8; 128];
        let len = self.read_small(root, settings::FILE_NAME, &mut text);
        let saved = settings::read(core::str::from_utf8(&text[..len]).unwrap_or(""));
        let start = self
            .songs
            .iter()
            .position(|s| songs::same(&s.name, saved.song))
            .unwrap_or(0);
        log!(
            "card: {} songs, starting with {}",
            self.songs.len(),
            self.songs.get(start).map_or("none", |s| s.name.as_str())
        );
        Ok((start as u16, saved.volume, saved.headphones))
    }

    /// 74+ clocks with CS high at 400 kHz, then the card's own start-up on the next access.
    fn restart(&mut self) -> Result<(), Error> {
        let mut result = Ok(());
        self.volumes.device(|card| {
            card.spi(|device| {
                let bus = device.bus_mut();
                bus.set_frequency(INIT_HZ);
                let _ = bus.blocking_write(&[0xFF; 10]);
            });
            card.mark_card_uninit();
            result = card.num_bytes().map(|_| ());
            card.spi(|device| device.bus_mut().set_frequency(READ_HZ));
            Clock
        });
        result.map_err(Error::DeviceError)
    }

    fn unmount(&mut self) {
        self.close_song();
        if let Some((volume, root)) = self.mounted.take() {
            let _ = self.volumes.close_dir(root);
            let _ = self.volumes.close_volume(volume);
        }
        self.songs.clear();
    }

    /// Finds every song in the root folder, with its picture if it has one.
    fn list(&mut self, root: RawDirectory) -> Result<(), Error> {
        // Pictures are collected first and matched to songs after, since either can come first.
        let pictures = &mut self.pictures;
        pictures.clear();
        let mut storage = [0u8; 128];
        let mut lfn = LfnBuffer::new(&mut storage);
        let found = &mut self.songs;
        found.clear();
        let mut skipped = 0;
        self.volumes
            .iterate_dir_lfn(root, &mut lfn, |entry, long_name| {
                if entry.attributes.is_directory() || entry.attributes.is_volume() {
                    return;
                }
                let mut short: String<12> = String::new();
                let _ = write!(short, "{}", entry.name);
                let name = long_name.unwrap_or(&short);
                let Some((kind, base)) = songs::classify(name) else {
                    return;
                };
                let base = truncated(base);
                let ok = match kind {
                    Kind::Song => found
                        .push(Song {
                            name: base,
                            wav: entry.name.clone(),
                            pic: None,
                        })
                        .is_ok(),
                    Kind::Picture => pictures.push((base, entry.name.clone())).is_ok(),
                };
                if !ok {
                    skipped += 1;
                }
            })?;
        if skipped > 0 {
            log!(
                "card: more than {} songs, {} files left out",
                MAX_SONGS,
                skipped
            );
        }
        self.songs
            .sort_unstable_by(|a, b| songs::compare(&a.name, &b.name));
        for song in self.songs.iter_mut() {
            song.pic = self
                .pictures
                .iter()
                .find(|(base, _)| songs::same(base, &song.name))
                .map(|(_, short)| short.clone());
        }
        Ok(())
    }

    /// Reads up to `buf.len()` bytes of a small file in the root. Returns 0 if there is none.
    fn read_small(&mut self, root: RawDirectory, name: &str, buf: &mut [u8]) -> usize {
        let Ok(file) = self.volumes.open_file_in_dir(root, name, Mode::ReadOnly) else {
            return 0;
        };
        let len = self.volumes.read(file, buf).unwrap_or(0);
        let _ = self.volumes.close_file(file);
        len
    }

    fn close_song(&mut self) {
        if let Some((file, _)) = self.open.wav.take() {
            let _ = self.volumes.close_file(file);
        }
        if let Some((file, _)) = self.open.pic.take() {
            let _ = self.volumes.close_file(file);
        }
    }

    /// Opens song `i` and its picture. Returns the song's format if it can be played, and the
    /// picture's frame count (0 for none or a bad picture). Err only if the card failed.
    pub fn open_song(&mut self, i: usize) -> Result<(Option<wav::Info>, u16), Error> {
        self.close_song();
        let Some((_, root)) = self.mounted else {
            return Err(Error::DeviceError(
                embedded_sdmmc::SdCardError::CardNotFound,
            ));
        };
        let Some(song) = self.songs.get(i) else {
            return Ok((None, 0));
        };
        let (wav_name, pic_name) = (song.wav.clone(), song.pic.clone());

        let file = self
            .volumes
            .open_file_in_dir(root, &wav_name, Mode::ReadOnly)?;
        let mut start = [0u8; wav::SEARCH_LEN];
        let len = self.volumes.read(file, &mut start)?;
        let file_len = self.volumes.file_length(file)?;
        match wav::parse(&start[..len], file_len) {
            Ok(info) => {
                self.volumes.file_seek_from_start(file, info.data_offset)?;
                self.open.wav = Some((file, info));
            }
            Err(e) => {
                log!(
                    "card: {} can't be played: {:?}",
                    self.songs[i].name.as_str(),
                    e
                );
                let _ = self.volumes.close_file(file);
            }
        }

        let mut frames = 0;
        if let Some(pic_name) = pic_name {
            let file = self
                .volumes
                .open_file_in_dir(root, &pic_name, Mode::ReadOnly)?;
            let mut header = [0u8; pic::HEADER_LEN];
            let len = self.volumes.read(file, &mut header)?;
            let file_len = self.volumes.file_length(file)?;
            match pic::Header::parse(&header[..len], file_len) {
                Ok(h) => {
                    frames = h.frames;
                    self.open.pic = Some((file, h));
                }
                Err(e) => {
                    log!(
                        "card: bad picture for {}: {:?}",
                        self.songs[i].name.as_str(),
                        e
                    );
                    let _ = self.volumes.close_file(file);
                }
            }
        }
        Ok((self.open.wav.map(|(_, info)| info), frames))
    }

    /// Reads frame `i` of the open picture into `self.frame`. Returns its delay in ms, or None
    /// if there is no picture or the frame couldn't be read.
    pub fn read_frame(&mut self, i: u16) -> Option<u32> {
        let (file, header) = self.open.pic?;
        if i >= header.frames {
            return None;
        }
        let v = &self.volumes;
        let mut delay = [0u8; 4];
        v.file_seek_from_start(file, header.delay_offset(i)).ok()?;
        (v.read(file, &mut delay).ok()? == 4).then_some(())?;
        v.file_seek_from_start(file, header.frame_offset(i)).ok()?;
        (v.read(file, &mut self.frame).ok()? == FRAME_BYTES).then_some(())?;
        Some(pic::playable_delay(u32::from_le_bytes(delay)))
    }

    /// Moves to `byte` bytes into the open song's sample data.
    pub fn seek_samples(&mut self, byte: u32) -> Result<(), Error> {
        if let Some((file, info)) = self.open.wav {
            self.volumes
                .file_seek_from_start(file, info.data_offset + byte.min(info.data_len))?;
        }
        Ok(())
    }

    /// Reads the open song's next sample bytes into `buf`, never past the sample data. Returns
    /// how many were read: 0 at the end.
    pub fn read_samples(&mut self, buf: &mut [u8]) -> Result<usize, Error> {
        let Some((file, info)) = self.open.wav else {
            return Ok(0);
        };
        let at = self.volumes.file_offset(file)?;
        let left = (info.data_offset + info.data_len).saturating_sub(at) as usize;
        let n = buf.len().min(left);
        if n == 0 {
            return Ok(0);
        }
        self.volumes.read(file, &mut buf[..n])
    }

    /// Writes settings.txt: the song's name, the volume and the output.
    pub fn save_settings(
        &mut self,
        song: usize,
        volume: u8,
        headphones: bool,
    ) -> Result<(), Error> {
        let Some((_, root)) = self.mounted else {
            return Ok(());
        };
        let name = self.songs.get(song).map_or("", |s| s.name.as_str());
        let mut text: String<128> = String::new();
        let saved = settings::Settings {
            song: name,
            volume,
            headphones,
        };
        let _ = settings::write(&mut text, &saved);
        let file = self.volumes.open_file_in_dir(
            root,
            settings::FILE_NAME,
            Mode::ReadWriteCreateOrTruncate,
        )?;
        let written = self.volumes.write(file, text.as_bytes());
        let closed = self.volumes.close_file(file);
        written.and(closed)
    }
}

/// `name` cut to `NAME_LEN` bytes, on a character boundary.
fn truncated(name: &str) -> Name {
    let mut out = Name::new();
    for c in name.chars() {
        if out.push(c).is_err() {
            break;
        }
    }
    out
}
