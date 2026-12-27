// The gable of a Bagas Godang drawn in light: two crossed boards, and slats of
// woven bamboo behind them that catch a slowly moving glow.

const VERTEX = "attribute vec2 at; void main() { gl_Position = vec4(at, 0.0, 1.0); }";

const FRAGMENT = `
precision highp float;
uniform vec2 size;
uniform vec2 apex;
uniform vec2 light;
uniform float scale;
uniform float reveal;

const float SLOPE = 0.62;
const vec3 RED = vec3(0.86, 0.13, 0.11);
const vec3 EMBER = vec3(0.98, 0.42, 0.18);
const vec3 GOLD = vec3(0.95, 0.72, 0.32);

float grain(vec2 at) {
  return fract(sin(dot(at, vec2(12.9898, 78.233))) * 43758.5453);
}

// One board, from its horn above the crossing down to the eaves.
vec3 board(float distance, float y) {
  float half_width = 4.5 + 0.007 * max(y, 0.0) - 0.05 * max(-y, 0.0);
  float raised = smoothstep(mix(900.0, -78.0, reveal), mix(1000.0, -66.0, reveal), y);
  float body = smoothstep(half_width + 0.9, half_width - 0.9, abs(distance));
  float sheen = 0.55 + 0.45 * distance / half_width;
  float near = exp(-pow((y - light.y) / 230.0, 2.0));
  float halo = exp(-abs(distance) / 30.0) * (0.05 + 0.2 * near);
  float spread = min(raised, smoothstep(-86.0, 10.0, y));
  return raised * GOLD * body * sheen * (0.42 + 0.75 * near) + spread * mix(RED, EMBER, 0.55) * halo;
}

void main() {
  vec2 p = vec2(gl_FragCoord.x, size.y - gl_FragCoord.y) / scale - apex;
  float steepness = sqrt(1.0 + SLOPE * SLOPE);
  float left = (p.x + SLOPE * p.y) / steepness;
  float right = (SLOPE * p.y - p.x) / steepness;
  float inside = smoothstep(5.0, 9.0, left) * smoothstep(5.0, 9.0, right);

  // Slats lean one way, then the other, row by row. Each has one bright edge.
  float row = p.y / 84.0;
  float lean = mod(floor(row), 2.0) * 2.0 - 1.0;
  float across = (p.x * lean + fract(row) * 84.0 * 0.8) / 42.0;
  float slat = pow(fract(across), 2.4) * smoothstep(1.0, 0.94, fract(across));
  float gap = smoothstep(0.0, 0.035, fract(row)) * smoothstep(1.0, 0.965, fract(row));
  float third = step(1.5, mod(floor(across), 3.0));

  vec2 away = p - light;
  float glow = exp(-dot(away, away) / 62000.0);
  vec3 weave = mix(RED, EMBER, 0.25 + 0.6 * third * glow) * slat * gap * (0.1 + 1.35 * glow);
  vec3 color = inside * weave * smoothstep(0.35, 1.0, reveal);

  color += board(left, p.y) + board(right, p.y);
  vec2 haze = (p - vec2(0.0, 340.0)) / vec2(560.0, 330.0);
  color += RED * 0.17 * exp(-dot(haze, haze)) * reveal;
  color *= 0.86 + 0.28 * grain(floor(gl_FragCoord.xy));
  color *= smoothstep(0.0, 0.3, gl_FragCoord.y / size.y);
  gl_FragColor = vec4(color, max(color.r, max(color.g, color.b)));
}`;

const FRAME = 1000 / 40;
const ENTRANCE = 1500;

export interface Point {
  x: number;
  y: number;
}

interface Frame {
  /** Where the boards cross, in CSS pixels from the top left. */
  apex: Point;
  /** The middle of the glow, seen from the crossing. */
  light: Point;
  /** How many device pixels make one pixel of the drawing. */
  scale: number;
  /** From 0, dark, to 1, fully lit. */
  reveal: number;
}

/** Prepares `canvas` and returns what draws a frame on it, or nothing without WebGL. */
function roofOn(canvas: HTMLCanvasElement, options: WebGLContextAttributes): ((frame: Frame) => void) | undefined {
  const gl = canvas.getContext("webgl", { antialias: false, ...options });
  const program = gl && link(gl);
  if (!program) return undefined;
  gl.useProgram(program);
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
  gl.enableVertexAttribArray(0);
  gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
  const place = (name: string) => gl.getUniformLocation(program, name);
  const places = { size: place("size"), apex: place("apex"), light: place("light"), scale: place("scale"), reveal: place("reveal") };
  return ({ apex, light, scale, reveal }) => {
    gl.viewport(0, 0, canvas.width, canvas.height);
    gl.uniform2f(places.size, canvas.width, canvas.height);
    gl.uniform2f(places.apex, apex.x, apex.y);
    gl.uniform2f(places.light, light.x, light.y);
    gl.uniform1f(places.scale, scale);
    gl.uniform1f(places.reveal, reveal);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  };
}

/** The roof as a picture of `width` by `height`, or nothing without WebGL. */
export function roofPicture(width: number, height: number, apex: Point, scale: number): HTMLCanvasElement | undefined {
  const canvas = document.createElement("canvas");
  canvas.width = width;
  canvas.height = height;
  const draw = roofOn(canvas, { preserveDrawingBuffer: true });
  if (!draw) return undefined;
  draw({ apex: { x: apex.x / scale, y: apex.y / scale }, light: { x: 0, y: 230 }, scale, reveal: 1 });
  return canvas;
}

/**
 * Lights the roof on `canvas` and marks it `lit`. `place` gives the crossing of
 * the boards for a width. Without a graphics chip nothing happens, and the
 * style sheet shows a plain gable instead.
 */
export function lightRoof(canvas: HTMLCanvasElement, place: (width: number) => Point): void {
  const draw = roofOn(canvas, { powerPreference: "low-power", failIfMajorPerformanceCaveat: true });
  if (!draw) return;
  canvas.classList.add("lit");

  const still = matchMedia("(prefers-reduced-motion: reduce)").matches;
  // The glow leans toward the pointer.
  const lean: Point = { x: 0, y: 0 };
  const aim: Point = { x: 0, y: 0 };
  let apex: Point = { x: 0, y: 0 };
  let scale = 1;
  let start = 0;
  let last = 0;
  let visible = true;
  let request = 0;

  function show(now: number): void {
    const elapsed = still ? ENTRANCE : now - start;
    const seconds = still ? 0 : elapsed / 1000;
    lean.x += (aim.x - lean.x) * 0.05;
    lean.y += (aim.y - lean.y) * 0.05;
    draw?.({
      apex,
      scale,
      light: { x: Math.sin(seconds * 0.31) * 85 + lean.x, y: 290 + Math.cos(seconds * 0.23) * 95 + lean.y },
      reveal: 1 - (1 - Math.min(elapsed / ENTRANCE, 1)) ** 3,
    });
  }

  function tick(now: number): void {
    request = 0;
    if (start === 0) start = now;
    if (now - last >= FRAME) {
      last = now;
      show(now);
    }
    if (visible && !still) request = requestAnimationFrame(tick);
  }

  new ResizeObserver(() => {
    scale = Math.min(devicePixelRatio, 1.5);
    canvas.width = Math.round(canvas.clientWidth * scale);
    canvas.height = Math.round(canvas.clientHeight * scale);
    apex = place(canvas.clientWidth);
    if (last > 0) show(last);
  }).observe(canvas);
  new IntersectionObserver(([entry]) => {
    visible = entry?.isIntersecting ?? true;
    if (visible && request === 0) request = requestAnimationFrame(tick);
  }).observe(canvas);
  addEventListener("pointermove", ({ clientX, clientY, pointerType }) => {
    if (pointerType !== "mouse" || still) return;
    const bounds = canvas.getBoundingClientRect();
    aim.x = Math.max(-190, Math.min(190, (clientX - bounds.left - apex.x) * 0.35));
    aim.y = Math.max(-150, Math.min(150, (clientY - bounds.top - apex.y - 290) * 0.35));
  });
}

function link(gl: WebGLRenderingContext): WebGLProgram | undefined {
  const program = gl.createProgram();
  for (const [type, source] of [
    [gl.VERTEX_SHADER, VERTEX],
    [gl.FRAGMENT_SHADER, FRAGMENT],
  ] as const) {
    const shader = gl.createShader(type);
    if (!shader) return undefined;
    gl.shaderSource(shader, source);
    gl.compileShader(shader);
    gl.attachShader(program, shader);
  }
  gl.bindAttribLocation(program, 0, "at");
  gl.linkProgram(program);
  if (gl.getProgramParameter(program, gl.LINK_STATUS)) return program;
  console.error(gl.getProgramInfoLog(program));
  return undefined;
}
