// Every sprite is a strip of 32x32 frames. The game rotates the snake's parts and never mirrors them.
pal({
  e: "#fff7d6", d: "#ffdf7a", k: "#0b1f3a",
  p: "#ff8fa3", P: "#d9577f", q: "#8f3568", h: "#ffe3dc",
  y: "#fff0cf", Y: "#eec690", z: "#b27a68",
  g: "#a5dd6c", G: "#58a85c", j: "#2c6a5c", i: "#e9ffc0",
  s: "#a9683f", S: "#5c3440", r: "#ff5d6c",
  w: "#141a3c", W: "#171f45", v: "#1f2d5f", V: "#2f4a86", u: "#6fa3cf",
})

const SIZE = 32
const HALF = 9
const TAU = Math.PI * 2
const LOOP = 16
const LONG_LOOP = 48

// Four tones each: border, flank, body, back.
const CORAL = ["#97294f", "#cf3a58", "#ee4c5c", "#ff7275"]
const INK = "#0f1428"
const EDGE = [
  ["#b98a6c", "#e8bd8e", "#ffe2ac", "#fff5d6"],
  ["#c9925f", "#f5c57e", "#ffe59a", "#fff8dc"],
  ["#dc9c50", "#ffd06a", "#ffea8c", "#ffffff"],
]

const each = (c, color) => {
  for (let y = 0; y < SIZE; y++) {
    for (let x = 0; x < SIZE; x++) {
      const key = color(x + 0.5, y + 0.5)
      if (key) { c.px(x, y, key) }
    }
  }
}

const tone = ([border, flank, body, back], rim, u) => {
  if (rim < 1.1) { return border }
  if (rim < 3) { return flank }
  return u < 2.2 ? back : body
}

// How lit the flowers are, 0 to 2: a short flash, then a slow fade.
const glow = (phase) => Math.round(2 * Math.pow(0.5 + 0.5 * Math.cos(phase * TAU), 2))

const HEART = ["#ffb443", "#ffc95c", "#ffe07a"]
const FOLD = ["#ffb9b4", "#ffcdbf", "#ffe3c8"]
const PETAL = ["#ffe6d2", "#fff1e0", "#ffffff"]

// Colour of the cherry blossom at (along, side) from its centre, null outside it. size is 1 on the body.
const flower = (along, side, size, level) => {
  const d = Math.hypot(along, side) / size
  if (d < 1.5) { return HEART[level] }

  const petals = [0, 1, 2, 3, 4].map((i) => (i / 5) * TAU)
  const inside = petals.some((turn) =>
    Math.hypot(along - Math.cos(turn) * 3.7 * size, side - Math.sin(turn) * 3.7 * size) < 2.25 * size)
  if (!inside) { return null }
  return d < 2.6 ? FOLD[level] : PETAL[level]
}

const paint = (blossom, rim, u) => blossom ?? tone(CORAL, rim, u)

anim("body", { w: SIZE, h: SIZE, frames: LOOP, fps: 10 }, (c) => each(c, (x, y) => {
  const u = Math.abs(y - 16)
  return u < HALF ? paint(flower(x - 16, y - 16, 1, glow(c.phase)), HALF - u, u) : null
}))

anim("corner", { w: SIZE, h: SIZE, frames: LOOP, fps: 10 }, (c) => each(c, (x, y) => {
  const r = Math.hypot(x, y - SIZE)
  const along = (Math.atan2(x, SIZE - y) - Math.PI / 4) * r
  const u = Math.abs(r - 16)
  return u < HALF ? paint(flower(along, 16 - r, 1, glow(c.phase)), HALF - u, u) : null
}))

// Three quick swings of the tip, fading, then a rest, twice per loop. The right side stays put.
const FLICK = [2, 4, 1, -3, -4, -1, 3, 4, 1, -2, -3, -1, 1, 2, 1]
const bend = (frame, x) => {
  const reach = Math.max(0, (22 - x) / 20)
  return (FLICK[(frame % 24) - 6] ?? 0) * Math.pow(reach, 1.4)
}

anim("tail", { w: SIZE, h: SIZE, frames: LONG_LOOP, fps: 10 }, (c) => each(c, (x, y) => {
  const half = x < 2 ? 0 : HALF * Math.pow(Math.min(1, (x - 1) / 29), 0.72)
  const side = y - 16 - bend(c.frame, x)
  const u = Math.abs(side)
  if (u >= half) { return null }
  const level = glow((c.frame % LOOP) / LOOP)
  if (x < 7) { return tone(EDGE[level], half - u, u) }
  return paint(flower(x - 20, side, 0.75, level), half - u, u)
}))

const headHalf = (x) => {
  if (x < 13) { return HALF + 2.6 * Math.sin((Math.max(0, x - 1) / 12) * (Math.PI / 2)) }
  return 11.6 * Math.pow(Math.max(0, 1 - Math.pow((x - 13) / 14.3, 2.2)), 1 / 2.1)
}

const inHead = (x, y) => Math.abs(y - 16) < headHalf(Math.max(x, 0))

const depth = (x, y) => {
  let best = 9
  for (let dy = -4; dy <= 4; dy++) {
    for (let dx = -4; dx <= 4; dx++) {
      if (!inHead(x + dx, y + dy)) { best = Math.min(best, Math.hypot(dx, dy)) }
    }
  }
  return best - 0.5
}

// Amber iris, round pupil, a glint; open is 2, half-shut 1, shut 0.
const eye = (x, u, open) => {
  const dx = x - 18
  const du = u - 7
  const d = Math.hypot(dx, du)
  if (d > 3.7) { return null }
  if (d > 2.95) { return CORAL[0] }
  if (open === 0) { return Math.abs(du) < 1 ? INK : CORAL[1] }
  if (open === 1 && Math.abs(du) > 1) { return CORAL[1] }
  if (dx > 0 && dx < 1 && du > -1 && du < 0) { return "#ffffff" }
  return Math.hypot(dx - 0.3, du) < 1.9 ? INK : "#ffc24a"
}

const eyeOpening = (frame) => {
  if (frame === 40 || frame === 42) { return 1 }
  return frame === 41 ? 0 : 2
}

const TONGUE = [0, 0, 1, 2, 3, 3, 2, 3, 3, 2, 1, 0]
const TONGUE_COLOR = "#ff9aa8"

const tongue = (c) => {
  const out = TONGUE[c.frame - 18] ?? 0
  if (out > 0) { c.rect(26, 15, out + 1, 2, TONGUE_COLOR) }
  if (out > 2) { [[29, 14], [29, 17], [30, 13], [30, 18]].forEach(([x, y]) => c.px(x, y, TONGUE_COLOR)) }
}

anim("head", { w: SIZE, h: SIZE, frames: LONG_LOOP, fps: 10 }, tongue, (c) => each(c, (x, y) => {
  if (!inHead(x, y)) { return null }
  const u = Math.abs(y - 16)
  const look = eye(x, u, eyeOpening(c.frame))
  if (look) { return look }
  if (x > 24 && x < 25 && u > 2 && u < 3) { return CORAL[0] }
  const blossom = flower(x - 8, y - 16, 1, glow((c.frame % LOOP) / LOOP))
  return paint(blossom, depth(x, y), x > 22 ? 3 : u)
}))

// The dango never turns: its light comes from the top left.
const ball = (c, cx, cy, tones) => {
  const [glint, light, base, dark] = tones
  for (let y = -6; y <= 6; y++) {
    for (let x = -6; x <= 6; x++) {
      const d = Math.hypot(x, y)
      if (d > 5.4) { continue }
      const shade = Math.hypot(x + 1.6, y + 1.9)
      let key = light
      if (shade > 4) { key = base }
      if (shade > 5.7) { key = dark }
      if (d > 4.5) { key = "k" }
      if (d <= 4.5 && (x === -2 || x === -1) && y === -3) { key = glint }
      if (d <= 4.5 && x === -3 && y === -2) { key = glint }
      c.px(cx + x, cy + y, key)
    }
  }
}

const sparkle = (c, x, y, age) => {
  if (age === 0 || age === 4) { c.px(x, y, "d") }
  if (age === 1 || age === 3) { c.px(x, y, "e"); c.px(x - 1, y, "d"); c.px(x + 1, y, "d"); c.px(x, y - 1, "d"); c.px(x, y + 1, "d") }
  if (age === 2) { c.hline(x - 2, y, 5, "d"); c.vline(x, y - 2, 5, "d"); c.rect(x - 1, y, 3, 1, "e"); c.px(x, y - 1, "e"); c.px(x, y + 1, "e") }
}

anim("apple", { w: SIZE, h: SIZE, frames: LOOP, fps: 10 }, (c) => {
  const lift = Math.round(Math.sin(c.phase * TAU))
  c.line(2, 30 + lift, 30, 2 + lift, "S", 2)
  c.line(2, 29 + lift, 29, 2 + lift, "s", 1)
  ball(c, 9, 23 + lift, ["i", "g", "G", "j"])
  ball(c, 16, 16 + lift, ["e", "y", "Y", "z"])
  ball(c, 23, 9 + lift, ["h", "p", "P", "q"])
  sparkle(c, 8, 8, c.frame - 2)
  sparkle(c, 25, 24, c.frame - 10)
})

// Three ripples per tile, each fading in, drifting and fading out in its own time.
const RIPPLES = [
  { x: 9, y: 6, delay: 0, width: 5 },
  { x: 25, y: 16, delay: 0.36, width: 4 },
  { x: 13, y: 26, delay: 0.7, width: 6 },
]

const ripple = (c, { x, y, delay, width }) => {
  const age = (c.phase + delay) % 1
  const life = Math.sin(age * Math.PI)
  const half = Math.round(width * life)
  if (half < 1) { return }

  const drift = Math.round(age * 4) - 2
  for (let dx = -half; dx <= half; dx++) {
    const drop = Math.abs(dx) > half * 0.55 ? 1 : 0
    const key = life > 0.75 && Math.abs(dx) < 2 ? "V" : "v"
    c.px((x + drift + dx + SIZE) % SIZE, (y + drop) % SIZE, key)
  }
}

anim("background", { w: SIZE, h: SIZE, frames: LOOP * 2, fps: 10 }, (c) => {
  c.rect(0, 0, SIZE, SIZE, "w")
  each(c, (x, y) => {
    const a = (x / SIZE) * TAU
    const b = (y / SIZE) * TAU
    return Math.sin(a + Math.sin(b) * 1.2 + c.phase * TAU) + Math.sin(b * 2 + Math.sin(a)) > 0.7 ? "W" : null
  })
  RIPPLES.forEach((r) => ripple(c, r))
})
