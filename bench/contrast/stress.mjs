// The color-contrast stress page: about 15k elements of text over backgrounds set on
// ancestors, with positioned badges and floats overlapping text, a fixed header, translucent
// layers, text shadows and form controls. Deterministic: the same page every time.
const COLORS = ['#777', '#333', '#999', '#fff', '#0a5', '#c00', '#555', '#aaa'];
const BGS = ['#fff', '#f4f4f4', '#222', 'rgba(0,0,0,.05)', '#ffd', '#036', 'transparent'];
const pick = (xs, i) => xs[i % xs.length];

function card(i) {
  const fg = pick(COLORS, i);
  const bg = pick(BGS, i * 3);
  const badge = i % 4 === 0
    ? `<span style="position:absolute;top:4px;right:4px;background:#c00;color:#fff;padding:0 4px">${i}</span>` : '';
  const float = i % 6 === 0 ? `<img alt="" width="40" height="40" style="float:left;margin-right:6px;background:#ccc">` : '';
  const shadow = i % 9 === 0 ? 'text-shadow:0 0 2px #000;' : '';
  const control = i % 5 === 0 ? `<input value="Value ${i}" style="color:${fg}"> <button>Go ${i}</button>` : '';
  return `<article style="position:relative;background:${bg};padding:8px;margin:4px;overflow:hidden">${badge}${float}`
    + `<h3 style="color:${fg};${shadow}">Card heading ${i}</h3>`
    + `<p style="color:${fg}">Body text for card ${i} with <a href="#c${i}">a link</a> and <strong>bold words</strong>.</p>`
    + `<ul><li>One ${i}</li><li style="opacity:.8">Two ${i}</li><li><em>Three</em> ${i}</li></ul>${control}</article>`;
}

export function stressPage(cards = 1400) {
  const sections = [];
  for (let s = 0; s < cards / 50; s++) {
    const inner = Array.from({ length: 50 }, (_, k) => card(s * 50 + k)).join('');
    sections.push(`<section style="background:${pick(BGS, s)};padding:4px"><h2>Section ${s}</h2>`
      + `<div style="position:relative">${inner}`
      + `<div style="position:absolute;left:0;top:${(s * 37) % 400}px;width:200px;height:30px;background:rgba(255,255,0,.4)"></div>`
      + `</div></section>`);
  }
  return `<!doctype html><html lang="en"><head><title>Contrast stress</title><style>body{margin:0;font:16px/1.4 Arial}</style></head>`
    + `<body><header style="position:fixed;top:0;left:0;right:0;height:40px;background:#036;color:#fff">Header</header>`
    + `<main style="padding-top:44px">${sections.join('')}</main></body></html>`;
}
