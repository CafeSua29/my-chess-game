// SVG path data for the piece art (gen-piece-art.mjs): absolute subpaths, measuring them, the
// silhouette of a drawing, moving and writing it back.

const ARGS = { M: 2, L: 2, H: 1, V: 1, C: 6, S: 4, Q: 4, T: 2, A: 7, Z: 0 };

/** Splits path data into subpaths of absolute M, L, C, Q, A and Z segments. */
export function parsePath(d) {
  const tokens = d.match(/[a-zA-Z]|-?(?:\d*\.\d+|\d+\.?)(?:e[-+]?\d+)?/gi) ?? [];
  const subpaths = [];
  let current = null;
  let x = 0;
  let y = 0;
  let startX = 0;
  let startY = 0;
  let lastControl = null;
  let lastCommand = '';
  let index = 0;
  let command = '';
  const flagAt = () => {
    // Arc flags may be written without a separator: "a1 1 0 01.5 2".
    const token = tokens[index];
    if (token.length > 1 && /^[01]/.test(token) && !token.startsWith('0.') && !token.startsWith('1.')) {
      tokens[index] = token.slice(1);
      return Number(token[0]);
    }
    index += 1;
    return Number(token);
  };
  while (index < tokens.length) {
    if (/^[a-zA-Z]$/.test(tokens[index])) {
      command = tokens[index];
      index += 1;
    } else if (command === 'M') command = 'L';
    else if (command === 'm') command = 'l';
    const upper = command.toUpperCase();
    const relative = command !== upper;
    const values = [];
    if (upper === 'A') {
      values.push(Number(tokens[index]), Number(tokens[index + 1]), Number(tokens[index + 2]));
      index += 3;
      values.push(flagAt(), flagAt());
      values.push(Number(tokens[index]), Number(tokens[index + 1]));
      index += 2;
    } else {
      for (let count = 0; count < ARGS[upper]; count += 1) values.push(Number(tokens[index + count]));
      index += ARGS[upper];
    }
    const px = (value) => (relative ? x + value : value);
    const py = (value) => (relative ? y + value : value);
    let control = null;
    switch (upper) {
      case 'M':
        x = px(values[0]);
        y = py(values[1]);
        startX = x;
        startY = y;
        current = [['M', x, y]];
        subpaths.push(current);
        break;
      case 'L':
        x = px(values[0]);
        y = py(values[1]);
        current.push(['L', x, y]);
        break;
      case 'H':
        x = px(values[0]);
        current.push(['L', x, y]);
        break;
      case 'V':
        y = py(values[0]);
        current.push(['L', x, y]);
        break;
      case 'C': {
        const seg = ['C', px(values[0]), py(values[1]), px(values[2]), py(values[3]), px(values[4]), py(values[5])];
        control = [seg[3], seg[4]];
        x = seg[5];
        y = seg[6];
        current.push(seg);
        break;
      }
      case 'S': {
        const first =
          'CS'.includes(lastCommand) && lastControl ? [2 * x - lastControl[0], 2 * y - lastControl[1]] : [x, y];
        const seg = ['C', first[0], first[1], px(values[0]), py(values[1]), px(values[2]), py(values[3])];
        control = [seg[3], seg[4]];
        x = seg[5];
        y = seg[6];
        current.push(seg);
        break;
      }
      case 'Q': {
        const seg = ['Q', px(values[0]), py(values[1]), px(values[2]), py(values[3])];
        control = [seg[1], seg[2]];
        x = seg[3];
        y = seg[4];
        current.push(seg);
        break;
      }
      case 'T': {
        const first =
          'QT'.includes(lastCommand) && lastControl ? [2 * x - lastControl[0], 2 * y - lastControl[1]] : [x, y];
        const seg = ['Q', first[0], first[1], px(values[0]), py(values[1])];
        control = first;
        x = seg[3];
        y = seg[4];
        current.push(seg);
        break;
      }
      case 'A': {
        const seg = ['A', values[0], values[1], values[2], values[3], values[4], px(values[5]), py(values[6])];
        x = seg[6];
        y = seg[7];
        current.push(seg);
        break;
      }
      case 'Z':
        current.push(['Z']);
        x = startX;
        y = startY;
        // A drawing command after Z starts a new subpath at the same point.
        current = [['M', x, y]];
        subpaths.push(current);
        break;
      default:
        throw new Error(`unknown path command ${command}`);
    }
    lastControl = control;
    lastCommand = upper;
  }
  return subpaths.filter((subpath) => subpath.length > 1);
}

function arcPoints(x1, y1, rx, ry, turn, large, sweep, x2, y2, steps) {
  if (rx === 0 || ry === 0) return [[x2, y2]];
  const phi = (turn * Math.PI) / 180;
  const cos = Math.cos(phi);
  const sin = Math.sin(phi);
  const dx = (x1 - x2) / 2;
  const dy = (y1 - y2) / 2;
  const xp = cos * dx + sin * dy;
  const yp = -sin * dx + cos * dy;
  let rxs = Math.abs(rx);
  let rys = Math.abs(ry);
  const lambda = (xp * xp) / (rxs * rxs) + (yp * yp) / (rys * rys);
  if (lambda > 1) {
    rxs *= Math.sqrt(lambda);
    rys *= Math.sqrt(lambda);
  }
  const num = rxs * rxs * rys * rys - rxs * rxs * yp * yp - rys * rys * xp * xp;
  const den = rxs * rxs * yp * yp + rys * rys * xp * xp;
  const factor = (large === sweep ? -1 : 1) * Math.sqrt(Math.max(0, num / den));
  const cxp = (factor * rxs * yp) / rys;
  const cyp = (-factor * rys * xp) / rxs;
  const cx = cos * cxp - sin * cyp + (x1 + x2) / 2;
  const cy = sin * cxp + cos * cyp + (y1 + y2) / 2;
  const angle = (ux, uy, vx, vy) => Math.atan2(ux * vy - uy * vx, ux * vx + uy * vy);
  const start = angle(1, 0, (xp - cxp) / rxs, (yp - cyp) / rys);
  let delta = angle((xp - cxp) / rxs, (yp - cyp) / rys, (-xp - cxp) / rxs, (-yp - cyp) / rys);
  if (!sweep && delta > 0) delta -= 2 * Math.PI;
  if (sweep && delta < 0) delta += 2 * Math.PI;
  const points = [];
  for (let step = 1; step <= steps; step += 1) {
    const theta = start + (delta * step) / steps;
    const ex = rxs * Math.cos(theta);
    const ey = rys * Math.sin(theta);
    points.push([cos * ex - sin * ey + cx, sin * ex + cos * ey + cy]);
  }
  return points;
}

/** The corners of a polygon that follows a subpath closely enough to measure it. */
export function flatten(subpath, steps = 8) {
  const points = [];
  let x = 0;
  let y = 0;
  for (const seg of subpath) {
    switch (seg[0]) {
      case 'M':
      case 'L':
        points.push([seg[1], seg[2]]);
        [x, y] = [seg[1], seg[2]];
        break;
      case 'C':
        for (let step = 1; step <= steps; step += 1) {
          const t = step / steps;
          const u = 1 - t;
          points.push([
            u * u * u * x + 3 * u * u * t * seg[1] + 3 * u * t * t * seg[3] + t * t * t * seg[5],
            u * u * u * y + 3 * u * u * t * seg[2] + 3 * u * t * t * seg[4] + t * t * t * seg[6],
          ]);
        }
        [x, y] = [seg[5], seg[6]];
        break;
      case 'Q':
        for (let step = 1; step <= steps; step += 1) {
          const t = step / steps;
          const u = 1 - t;
          points.push([
            u * u * x + 2 * u * t * seg[1] + t * t * seg[3],
            u * u * y + 2 * u * t * seg[2] + t * t * seg[4],
          ]);
        }
        [x, y] = [seg[3], seg[4]];
        break;
      case 'A':
        points.push(...arcPoints(x, y, seg[1], seg[2], seg[3], seg[4], seg[5], seg[6], seg[7], steps * 2));
        [x, y] = [seg[6], seg[7]];
        break;
      default:
        break;
    }
  }
  return points;
}

/** The area of a polygon; its sign tells which way round the corners go. */
export function signedArea(points) {
  let sum = 0;
  for (let index = 0; index < points.length; index += 1) {
    const [x1, y1] = points[index];
    const [x2, y2] = points[(index + 1) % points.length];
    sum += x1 * y2 - x2 * y1;
  }
  return sum / 2;
}

function contains(points, [px, py]) {
  let inside = false;
  for (let index = 0, last = points.length - 1; index < points.length; last = index, index += 1) {
    const [xi, yi] = points[index];
    const [xj, yj] = points[last];
    if (yi > py !== yj > py && px < ((xj - xi) * (py - yi)) / (yj - yi) + xi) inside = !inside;
  }
  return inside;
}

/** The subpaths that lie inside no other: the silhouette of the drawing, its holes filled. */
export function outline(subpaths) {
  const shapes = subpaths.map((subpath) => {
    const points = flatten(subpath);
    return { subpath, points, size: Math.abs(signedArea(points)) };
  });
  return shapes
    .filter((shape) => {
      // Most of its corners inside a larger shape: a hole or a detail of that one.
      return !shapes.some((other) => {
        if (other === shape || other.size <= shape.size) return false;
        const inside = shape.points.filter((point) => contains(other.points, point)).length;
        return inside > shape.points.length / 2;
      });
    })
    .filter((shape) => shape.size > 0)
    .map((shape) => shape.subpath);
}

/** The box around subpaths. */
export function bounds(subpaths) {
  const points = subpaths.flatMap((subpath) => flatten(subpath, 12));
  const xs = points.map((point) => point[0]);
  const ys = points.map((point) => point[1]);
  return { left: Math.min(...xs), right: Math.max(...xs), top: Math.min(...ys), bottom: Math.max(...ys) };
}

/** Scales and moves subpaths: (x, y) becomes (x * scale + dx, y * scale + dy). */
export function place(subpaths, { scale, dx, dy }) {
  const fx = (value) => value * scale + dx;
  const fy = (value) => value * scale + dy;
  return subpaths.map((subpath) =>
    subpath.map((seg) => {
      switch (seg[0]) {
        case 'M':
        case 'L':
          return [seg[0], fx(seg[1]), fy(seg[2])];
        case 'C':
          return ['C', fx(seg[1]), fy(seg[2]), fx(seg[3]), fy(seg[4]), fx(seg[5]), fy(seg[6])];
        case 'Q':
          return ['Q', fx(seg[1]), fy(seg[2]), fx(seg[3]), fy(seg[4])];
        case 'A':
          return ['A', seg[1] * scale, seg[2] * scale, seg[3], seg[4], seg[5], fx(seg[6]), fy(seg[7])];
        default:
          return seg;
      }
    }),
  );
}

/** One decimal is a fifth of a pixel on a piece 200 pixels wide. */
const short = (value) => String(Number(value.toFixed(1)));

/** Path data of subpaths. */
export function serialize(subpaths) {
  return subpaths
    .map((subpath) =>
      subpath.map((seg) => (seg[0] === 'Z' ? 'Z' : seg[0] + seg.slice(1).map(short).join(' '))).join(''),
    )
    .join('');
}
