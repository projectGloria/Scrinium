// Calm, glassy two-tone chime synthesized with the Web Audio API (no external audio assets).

const MUTE_KEY = "scrinium.notifyMuted";

let ctx: AudioContext | null = null;

function audioContext(): AudioContext | null {
  if (typeof window === "undefined") return null;
  const Ctor = window.AudioContext ?? (window as unknown as { webkitAudioContext?: typeof AudioContext }).webkitAudioContext;
  if (!Ctor) return null;
  ctx ??= new Ctor();
  if (ctx.state === "suspended") void ctx.resume();
  return ctx;
}

export function playCalmChime() {
  if (localStorage.getItem(MUTE_KEY) === "1") return;
  const ac = audioContext();
  if (!ac) return;

  const now = ac.currentTime;
  const master = ac.createGain();
  master.gain.setValueAtTime(0.22, now);

  // Warm low-pass filter to keep the chime smooth and never harsh.
  const filter = ac.createBiquadFilter();
  filter.type = "lowpass";
  filter.frequency.setValueAtTime(3200, now);
  filter.connect(master);
  master.connect(ac.destination);

  // First tone: warm D5 + soft octave overtone.
  tone(ac, filter, 587.33, now, 0.018, 0.68, 0.7);
  tone(ac, filter, 1174.66, now, 0.02, 0.45, 0.14);

  // Second tone (85ms later): airy A5 + delicate E6 shimmer (open fifth + ninth feel).
  tone(ac, filter, 880.0, now + 0.085, 0.022, 0.92, 0.78);
  tone(ac, filter, 1318.51, now + 0.095, 0.025, 0.75, 0.12);
}

function tone(
  ac: AudioContext,
  dest: AudioNode,
  freq: number,
  start: number,
  attack: number,
  release: number,
  peak: number,
) {
  const osc = ac.createOscillator();
  const gain = ac.createGain();
  osc.type = "sine";
  osc.frequency.setValueAtTime(freq, start);

  gain.gain.setValueAtTime(0.0001, start);
  gain.gain.linearRampToValueAtTime(peak, start + attack);
  gain.gain.exponentialRampToValueAtTime(0.0001, start + attack + release);

  osc.connect(gain);
  gain.connect(dest);
  osc.start(start);
  osc.stop(start + attack + release + 0.03);
}
