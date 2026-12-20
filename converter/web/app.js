// The page: adding songs and pictures, previewing the pictures as the music box shows them, and
// saving everything as one zip for the SD card. The Rust side (pkg/) converts; the browser
// decodes the audio (resampling it on the way) and the pictures other than GIFs.

import init, { song_wav, base_name, Picture, Zip } from "./pkg/mp3box_converter.js";

const $ = (selector, root = document) => root.querySelector(selector);
const ready = init();

const AUDIO = /\.(mp3|m4a|aac|ogg|oga|opus|flac|wav|wave|webm)$/i;
const IMAGE = /\.(gif|png|jpe?g|bmp|webp|avif)$/i;
/// Still pictures are shrunk to this size in the browser before conversion.
const MAX_SIDE = 512;
/// Matches the device: frames show for at least this long, and a delay of 0 means 100 ms.
const MIN_DELAY = 30;
const ZERO_DELAY = 100;

/** `chosen`: the picture was picked by hand, so adding files doesn't change it.
 * @type {{id: number, file: File, name: string, picture: number | null, chosen?: boolean,
 *          look: {fit: string, dither: string, invert: boolean, brightness: number}}[]} */
let songs = [];
/** @type {Map<number, {file: File, name: string, picture: Picture}>} */
const pictures = new Map();
let nextId = 1;

const stem = (name) => {
  const i = name.lastIndexOf(".");
  return i > 0 ? name.slice(0, i) : name;
};

function showError(message) {
  const el = $("#error");
  el.textContent = message;
  el.hidden = !message;
}

// --- Adding files ----------------------------------------------------------------------------

async function addFiles(files) {
  await ready;
  showError("");
  const problems = [];
  const added = [...files].sort((a, b) => a.name.localeCompare(b.name, undefined, { numeric: true }));
  for (const file of added) {
    const isImage = file.type.startsWith("image/") || IMAGE.test(file.name);
    const isAudio = file.type.startsWith("audio/") || AUDIO.test(file.name);
    try {
      if (isImage) {
        const id = nextId++;
        pictures.set(id, { file, name: stem(file.name), picture: await decodePicture(file) });
      } else if (isAudio) {
        songs.push({
          id: nextId++,
          file,
          name: stem(file.name),
          picture: null,
          look: { fit: "whole", dither: "auto", invert: false, brightness: 0 },
        });
      } else {
        problems.push(`${file.name} isn't a song or a picture.`);
      }
    } catch (e) {
      problems.push(`${file.name}: ${e.message || e}`);
    }
  }
  pair();
  render();
  showError(problems.join(" "));
}

async function decodePicture(file) {
  if (/\.gif$/i.test(file.name) || file.type === "image/gif") {
    return Picture.from_gif(new Uint8Array(await file.arrayBuffer()));
  }
  let bitmap;
  try {
    bitmap = await createImageBitmap(file);
  } catch {
    throw new Error("this picture can't be opened.");
  }
  const scale = Math.min(1, MAX_SIDE / Math.max(bitmap.width, bitmap.height));
  const w = Math.max(1, Math.round(bitmap.width * scale));
  const h = Math.max(1, Math.round(bitmap.height * scale));
  const canvas = document.createElement("canvas");
  canvas.width = w;
  canvas.height = h;
  const ctx = canvas.getContext("2d");
  ctx.imageSmoothingQuality = "high";
  ctx.drawImage(bitmap, 0, 0, w, h);
  bitmap.close();
  return Picture.from_rgba(w, h, ctx.getImageData(0, 0, w, h).data);
}

/** Gives each song without a picture the picture with the same name, if there is one. */
function pair() {
  for (const song of songs) {
    if (song.chosen || (song.picture !== null && pictures.has(song.picture))) continue;
    song.picture = null;
    const key = stem(song.file.name).toLowerCase();
    for (const [id, p] of pictures) {
      if (p.name.toLowerCase() === key) song.picture = id;
    }
  }
}

// --- The song list ---------------------------------------------------------------------------

const timers = new Map();

function render() {
  for (const t of timers.values()) clearTimeout(t);
  timers.clear();
  const list = $("#songs");
  list.replaceChildren();
  if (!songs.length) {
    list.innerHTML = '<p class="empty">No songs yet.</p>';
  }
  songs.forEach((song, i) => list.append(renderSong(song, i)));
  $("#save").disabled = !songs.length;
}

function renderSong(song, index) {
  const row = $("#song-template").content.firstElementChild.cloneNode(true);
  $(".number", row).textContent = `${index + 1}.`;
  $(".file", row).textContent = song.file.name;

  const name = $(".name", row);
  name.value = song.name;
  name.addEventListener("change", () => (song.name = name.value.trim() || stem(song.file.name)));

  $(".up", row).disabled = index === 0;
  $(".down", row).disabled = index === songs.length - 1;
  $(".up", row).addEventListener("click", () => move(index, -1));
  $(".down", row).addEventListener("click", () => move(index, 1));
  $(".remove", row).addEventListener("click", () => {
    songs.splice(index, 1);
    render();
  });

  const select = $(".picture", row);
  select.append(new Option("None: show a music note", ""));
  for (const [id, p] of pictures) select.append(new Option(p.file.name, String(id)));
  select.value = song.picture === null ? "" : String(song.picture);
  select.addEventListener("change", () => {
    song.picture = select.value ? Number(select.value) : null;
    song.chosen = true;
    update();
  });

  const look = song.look;
  const fit = $(".fit", row);
  const dither = $(".dither", row);
  const invert = $(".invert", row);
  const brightness = $(".brightness", row);
  fit.value = look.fit;
  dither.value = look.dither;
  invert.checked = look.invert;
  brightness.value = look.brightness;
  const changed = () => {
    Object.assign(look, {
      fit: fit.value,
      dither: dither.value,
      invert: invert.checked,
      brightness: Number(brightness.value),
    });
    update();
  };
  for (const el of [fit, dither, invert]) el.addEventListener("change", changed);
  brightness.addEventListener("input", changed);

  const canvas = $("canvas", row);
  const update = () => {
    $(".look", row).hidden = song.picture === null;
    preview(song, canvas);
  };
  update();
  return row;
}

function move(index, by) {
  const [song] = songs.splice(index, 1);
  songs.splice(index + by, 0, song);
  render();
}

/** The song's .pic file, or null if it has no picture. */
function picFile(song) {
  const p = pictures.get(song.picture);
  if (!p) return null;
  const { fit, invert, brightness } = song.look;
  let dither = song.look.dither;
  if (dither === "auto") dither = p.picture.frame_count() > 1 ? "pattern" : "diffuse";
  return p.picture.render(fit, dither, invert, brightness);
}

/** Plays the song's picture on its canvas, as the device will show it. */
function preview(song, canvas) {
  clearTimeout(timers.get(song.id));
  const ctx = canvas.getContext("2d");
  const pic = picFile(song);
  if (!pic) {
    drawNote(ctx);
    return;
  }
  const view = new DataView(pic.buffer, pic.byteOffset, pic.byteLength);
  const count = view.getUint16(8, true);
  const image = ctx.createImageData(128, 64);
  let frame = 0;
  const show = () => {
    const at = 12 + 4 * count + 1024 * frame;
    for (let y = 0; y < 64; y++) {
      for (let x = 0; x < 128; x++) {
        const on = (pic[at + (y >> 3) * 128 + x] >> (y & 7)) & 1;
        const i = (y * 128 + x) * 4;
        image.data[i] = image.data[i + 1] = image.data[i + 2] = on ? 235 : 0;
        image.data[i + 3] = 255;
      }
    }
    ctx.putImageData(image, 0, 0);
    if (count > 1) {
      const stored = view.getUint32(12 + 4 * frame, true);
      const delay = stored === 0 ? ZERO_DELAY : Math.max(MIN_DELAY, stored);
      frame = (frame + 1) % count;
      timers.set(song.id, setTimeout(show, delay));
    }
  };
  show();
}

/** The device's built-in music-note picture, roughly. */
function drawNote(ctx) {
  ctx.fillStyle = "#000";
  ctx.fillRect(0, 0, 128, 64);
  ctx.fillStyle = "#ebebeb";
  ctx.beginPath();
  ctx.ellipse(49, 50, 11, 8, 0, 0, Math.PI * 2);
  ctx.ellipse(77, 44, 11, 8, 0, 0, Math.PI * 2);
  ctx.fill();
  ctx.fillRect(54, 12, 6, 38);
  ctx.fillRect(82, 6, 6, 38);
  ctx.beginPath();
  ctx.moveTo(54, 12);
  ctx.lineTo(88, 6);
  ctx.lineTo(88, 16);
  ctx.lineTo(54, 22);
  ctx.fill();
}

// --- Saving ----------------------------------------------------------------------------------

async function save() {
  showError("");
  const button = $("#save");
  button.disabled = true;
  $("#working").hidden = false;
  const rate = Number($("#rate").value);
  const even = $("#even").checked;
  const zip = new Zip();
  const problems = [];
  try {
    for (const [i, song] of songs.entries()) {
      $("#working-text").textContent = `Converting ${i + 1} of ${songs.length}: ${song.name}`;
      $("#progress").max = songs.length;
      $("#progress").value = i;
      const base = base_name(i, songs.length, song.name);
      try {
        const wav = song_wav(await decodeSong(song.file, rate), rate, even);
        if (wav.length <= 44) throw new Error("it's silent.");
        zip.add(`${base}.wav`, wav);
      } catch (e) {
        problems.push(`${song.file.name} was left out: ${e.message || e}`);
        continue;
      }
      const pic = picFile(song);
      if (pic) zip.add(`${base}.pic`, pic);
    }
    $("#progress").value = songs.length;
    download(zip.finish(), "music-box-songs.zip");
  } finally {
    button.disabled = false;
    $("#working").hidden = true;
  }
  showError(problems.join(" "));
}

/** Decodes a song to mono at `rate`. The browser's decoder resamples to the context's rate. */
async function decodeSong(file, rate) {
  const ctx = new OfflineAudioContext(1, 1, rate);
  let buffer;
  try {
    buffer = await ctx.decodeAudioData(await file.arrayBuffer());
  } catch {
    throw new Error("this browser can't play this kind of file.");
  }
  const mono = new Float32Array(buffer.length);
  for (let c = 0; c < buffer.numberOfChannels; c++) {
    const data = buffer.getChannelData(c);
    for (let i = 0; i < mono.length; i++) mono[i] += data[i] / buffer.numberOfChannels;
  }
  return mono;
}

function download(bytes, name) {
  const url = URL.createObjectURL(new Blob([bytes], { type: "application/zip" }));
  const a = document.createElement("a");
  a.href = url;
  a.download = name;
  a.click();
  setTimeout(() => URL.revokeObjectURL(url), 10_000);
}

// --- Wiring ----------------------------------------------------------------------------------

const drop = $("#drop");
$("#files").addEventListener("change", (e) => {
  // Copied first: clearing the input (so the same file can be added again) empties its list.
  const files = [...e.target.files];
  e.target.value = "";
  addFiles(files);
});
drop.addEventListener("dragover", (e) => {
  e.preventDefault();
  drop.classList.add("over");
});
drop.addEventListener("dragleave", () => drop.classList.remove("over"));
drop.addEventListener("drop", (e) => {
  e.preventDefault();
  drop.classList.remove("over");
  addFiles([...e.dataTransfer.files]);
});
drop.addEventListener("keydown", (e) => {
  if (e.key === "Enter" || e.key === " ") $("#files").click();
});
$("#save").addEventListener("click", () => save().catch((e) => showError(String(e.message || e))));

if ("serviceWorker" in navigator && location.protocol === "https:") {
  navigator.serviceWorker.register("sw.js");
}
