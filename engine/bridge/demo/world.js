// 구슬 놀이의 규칙과 물리. 화면과 무관하므로 그리는 방법을 바꿔도 그대로 쓴다
export const COLORS = [
  { name: 'steel', color: [.78, .77, .75], metal: 1, rough: .12 }, { name: 'glass', color: [.93, .97, .96], rough: .05, glass: 1.5 }, { name: 'cobalt', color: [.025, .09, .46], rough: .18 },
  { name: 'lemon', color: [.86, .60, .04], rough: .3 }, { name: 'vermilion', color: [.74, .075, .03], rough: .22 }, { name: 'white', color: [.82, .81, .78], rough: .35 }];
export const BOWL = { R: 1.25, th: .06, open: 1.08, lift: .07 };               // 안쪽 반지름, 두께, 벌어진 각도, 바닥에서 띄운 높이
const CY = BOWL.R + BOWL.lift, RIMR = BOWL.R * Math.sin(BOWL.open), RIMY = CY - BOWL.R * Math.cos(BOWL.open), G = 16, H = 1 / 240;
export class World {
  constructor(max = 48) { this.max = max; this.balls = []; this.t = 0; this.acc = 0; this.seed = 7; this.hits = []; this.next = 0; }
  rnd() { this.seed = (this.seed * 1664525 + 1013904223) >>> 0; return this.seed / 2 ** 32; }
  drop(x, z) { // 같은 자리를 연달아 눌러도 겹치지 않게 조금씩 비켜 떨어뜨린다
    const l = Math.hypot(x, z), k = l > .85 ? .85 / l : 1, r = .075 + .075 * this.rnd(), b = { r, m: r ** 3 * 1000, p: [x * k + (this.rnd() - .5) * .05, 2.1 + this.rnd() * .2, z * k + (this.rnd() - .5) * .05], v: [0, -1, 0], w: [0, 0, 0], q: [0, 0, 0, 1], mat: this.next % COLORS.length, out: false, id: this.next % this.max };
    if (this.balls.some(o => Math.hypot(o.p[0] - b.p[0], o.p[1] - b.p[1], o.p[2] - b.p[2]) < o.r + r)) b.p[1] += .4; b.mat = b.id % COLORS.length; this.next++; this.balls = this.balls.filter(o => o.id !== b.id); this.balls.push(b);
  }
  kick() { for (const b of this.balls) if (!b.out) { b.v[1] += 4.2 + 1.6 * this.rnd(); b.v[0] += -b.p[0] * 1.2 + (this.rnd() - .5) * 1.4; b.v[2] += -b.p[2] * 1.2 + (this.rnd() - .5) * 1.4; } this.hits.push({ t: this.t, name: 'kick', power: 1, p: [0, .1, 0] }); }
  advance(dt) { this.acc += Math.min(dt, .1); while (this.acc >= H) { this.step(); this.acc -= H; } }
  touch(a, b, n, depth) { // a와 b(없으면 고정된 면)의 접촉. n은 a를 밀어내는 방향
    const ia = 1 / a.m, ib = b ? 1 / b.m : 0, ra = -a.r, rb = b ? b.r : 0, fix = Math.max(0, depth - .0005) * .4 / (ia + ib); for (let i = 0; i < 3; i++) { a.p[i] += n[i] * fix * ia; if (b) b.p[i] -= n[i] * fix * ib; }
    const cx = (w, k) => [(w[1] * n[2] - w[2] * n[1]) * k, (w[2] * n[0] - w[0] * n[2]) * k, (w[0] * n[1] - w[1] * n[0]) * k], sa = cx(a.w, ra), sb = b ? cx(b.w, rb) : [0, 0, 0], rel = [0, 1, 2].map(i => a.v[i] + sa[i] - (b ? b.v[i] + sb[i] : 0)), vn = rel[0] * n[0] + rel[1] * n[1] + rel[2] * n[2]; if (vn >= 0) return;
    const j = -(1 + (vn < -.5 ? .48 : 0)) * vn / (ia + ib), tv = rel.map((v, i) => v - vn * n[i]), tl = Math.hypot(...tv), f = tl > 1e-6 ? Math.min(.35 * j, tl / (3.5 * (ia + ib))) / tl : 0, imp = [0, 1, 2].map(i => n[i] * j - tv[i] * f);
    const spin = (o, k, inv, s) => { const I = inv / (.4 * o.r * o.r) * k * s, t = tv.map(v => -v * f); o.w[0] += (n[1] * t[2] - n[2] * t[1]) * I; o.w[1] += (n[2] * t[0] - n[0] * t[2]) * I; o.w[2] += (n[0] * t[1] - n[1] * t[0]) * I; };
    for (let i = 0; i < 3; i++) { a.v[i] += imp[i] * ia; if (b) b.v[i] -= imp[i] * ib; } spin(a, ra, ia, 1); if (b) spin(b, rb, ib, -1);
    if (vn < -.7) this.hits.push({ t: this.t, name: 'hit', power: Math.min(1, -vn / 8), size: a.r, mat: a.mat, other: b ? b.mat : -1, p: [...a.p] });
  }
  step() {
    this.t += H; const B = this.balls; for (const b of B) { b.v[1] -= G * H; for (let i = 0; i < 3; i++) { b.v[i] *= .9998; b.w[i] *= .998; b.p[i] += b.v[i] * H; } }
    for (let it = 0; it < 4; it++) {
      for (let i = 0; i < B.length; i++) for (let j = 0; j < i; j++) { const a = B[i], b = B[j], d = [a.p[0] - b.p[0], a.p[1] - b.p[1], a.p[2] - b.p[2]], l = Math.hypot(...d), s = a.r + b.r; if (l < s && l > 1e-6) this.touch(a, b, d.map(v => v / l), s - l); }
      for (const b of B) { const c = [b.p[0], b.p[1] - CY, b.p[2]], l = Math.hypot(...c), hr = Math.hypot(b.p[0], b.p[2]); if (b.p[1] > RIMY) b.out = hr > RIMR;
        if (b.p[1] - b.r < 0) this.touch(b, null, [0, 1, 0], b.r - b.p[1]);
        if (hr > RIMR * .5 && Math.abs(b.p[1] - RIMY) < b.r && b.p[1] > RIMY - .02) { const k = (RIMR + BOWL.th / 2) / hr, d = [b.p[0] * (1 - k), b.p[1] - RIMY, b.p[2] * (1 - k)], e = Math.hypot(...d); if (e < b.r + BOWL.th / 2 && e > 1e-6) this.touch(b, null, d.map(v => v / e), b.r + BOWL.th / 2 - e); }
        else if (c[1] < -BOWL.R * Math.cos(BOWL.open)) { if (!b.out && l > BOWL.R - b.r) this.touch(b, null, c.map(v => -v / l), l - BOWL.R + b.r); if (b.out && l < BOWL.R + BOWL.th + b.r) this.touch(b, null, c.map(v => v / l), BOWL.R + BOWL.th + b.r - l); } }
    }
    for (const b of B) { const [x, y, z, w] = b.q, [a, c, d] = b.w.map(v => v * H / 2), q = [x + a * w + c * z - d * y, y + c * w + d * x - a * z, z + d * w + a * y - c * x, w - a * x - c * y - d * z], l = Math.hypot(...q); b.q = q.map(v => v / l); }
  }
}
