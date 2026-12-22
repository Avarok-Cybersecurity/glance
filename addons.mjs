// The site's add-on (refresh.toml `addon`, site/README.md "Add-ons"): the home page carries two,
// the live comparison (demo/addon.mjs) and Try now (try/addon.mjs). This joins their results in
// that order: CSS and markup concatenated, one inline script holding both, files merged (a path
// served by both is an error), and the CSP widened as far as either asks.
import demo from './demo/addon.mjs';
import tryNow from './try/addon.mjs';

const join = (a, b) => [a, b].filter((s) => s !== '').join('\n');

/** Pure: the two add-on results as one. */
export function mergeAddons(a, b) {
  for (const path of Object.keys(b.files)) if (Object.hasOwn(a.files, path)) throw new Error(`addons.mjs: both add-ons serve ${path}`);
  const csp = {};
  for (const key of new Set([...Object.keys(a.csp), ...Object.keys(b.csp)])) csp[key] = a.csp[key] === true || b.csp[key] === true;
  return {
    css: join(a.css, b.css),
    home: { afterStats: join(a.home.afterStats, b.home.afterStats), endOfMain: join(a.home.endOfMain, b.home.endOfMain) },
    script: join(a.script, b.script),
    files: { ...a.files, ...b.files },
    csp,
  };
}

export default async function addons(input) {
  return mergeAddons(await demo(input), await tryNow(input));
}
