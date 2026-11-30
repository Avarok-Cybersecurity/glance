// setup/teardown, the virtual tree, utils, commons, plugins and externalAPIs in Chromium
// (api-utils.md, api-reporters.md, api-frames.md).
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { doc, harness, inject, type Harness } from './page.js';

let h: Harness;
beforeAll(async () => { h = await harness(); });
afterAll(async () => { await h.close(); });

const SHADOW = doc('<main id="m"><p class="x" id="p1">a</p><div id="host"></div></main>'
  + '<script>const r=document.getElementById("host").attachShadow({mode:"open"});r.innerHTML="<p class=x id=p2>s</p><section><slot></slot></section>";'
  + 'const s=document.createElement("span");s.id="sl";document.getElementById("host").appendChild(s);</script>');

describe('the virtual tree', () => {
  it('setup builds it once, teardown clears it, run discards it', async () => {
    const page = await h.open(SHADOW);
    await inject(h, page);
    const out = await page.evaluate(async () => {
      const axe = window.axe;
      const root = axe.setup() as { actualNode: Node };
      let again = '';
      try { axe.setup(); } catch (e) { again = (e as Error).message; }
      const found = axe.utils.querySelectorAll(root, 'p.x').map((v) => (v.actualNode as Element).id);
      const deep = axe.utils.querySelectorAll(root, 'main p').map((v) => (v.actualNode as Element).id);
      const fromTree = axe.utils.getNodeFromTree(document.getElementById('p1') as Element)?.actualNode === document.getElementById('p1');
      const hadTree = axe._tree !== undefined;
      axe.teardown();
      const afterTeardown = axe._tree === undefined;
      axe.setup();
      await axe.run({ runOnly: ['blink'] });
      return { isRoot: root.actualNode === document.documentElement, again, found, deep, fromTree, hadTree, afterTeardown, afterRun: axe._tree === undefined };
    });
    expect(out).toEqual({
      isRoot: true, again: 'Axe is already setup. Call `axe.teardown()` before calling `axe.setup` again.',
      found: ['p1', 'p2'], deep: ['p1', 'p2'], fromTree: true, hadTree: true, afterTeardown: true, afterRun: true,
    });
  });

  it('serialises elements with DqElement once a tree exists', async () => {
    const page = await h.open(SHADOW);
    await inject(h, page);
    const out = await page.evaluate(() => {
      const axe = window.axe;
      let before = '';
      try { void new axe.utils.DqElement(document.getElementById('p1') as Element).selector; } catch (e) { before = (e as Error).message; }
      axe.setup();
      const dq = new axe.utils.DqElement(document.getElementById('p1') as Element);
      return { before, selector: dq.selector, json: Object.keys(dq.toJSON()) };
    });
    expect(out.before).toBe('Expect axe._selectorData to be set up');
    expect(out.selector).toEqual(['#p1']);
    expect(out.json).toEqual(['selector', 'source', 'xpath', 'ancestry', 'nodeIndexes', 'fromFrame']);
  });
});

describe('utils and commons', () => {
  it('shadowSelect, getStandards, uuid, toArray, the context predicates and getComposedParent', async () => {
    const page = await h.open(SHADOW);
    await inject(h, page);
    const out = await page.evaluate(() => {
      const { utils, commons } = window.axe;
      const std = utils.getStandards() as { ariaRoles: Record<string, { type: string }>; cssColors: Record<string, number[]> };
      const slotted = document.getElementById('sl') as Element;
      return {
        shadow: utils.shadowSelect(['#host', '#p2'])?.id,
        all: utils.shadowSelectAll(['#host', 'p']).map((e) => e.id),
        button: std.ariaRoles.button?.type,
        red: std.cssColors.red,
        uuid: /^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/.test(utils.uuid() as string),
        arr: utils.toArray(document.querySelectorAll('p')).length,
        preds: [utils.isContextObject({ include: [] }), utils.isContextObject('a'), utils.isLabelledFramesSelector({ fromFrames: [] }),
          utils.isLabelledShadowDomSelector({ fromShadowDom: [] }), utils.isContextProp('#a'), utils.isContextProp(5)],
        parent: (commons.dom.getComposedParent(slotted) as Element | null)?.localName,
        root: commons.dom.getRootNode(document.getElementById('p1') as Element) === document,
      };
    });
    expect(out).toEqual({
      shadow: 'p2', all: ['p2'], button: 'widget', red: [255, 0, 0, 1], uuid: true, arr: 1,
      preds: [true, false, true, true, true, false], parent: 'section', root: true,
    });
  });

  it('commons over the core facts, on the documented examples (api-utils.md)', async () => {
    const page = await h.open(doc('<label for="i">L</label><input id="i"><button id="b">Go</button><div id="d">x</div>'
      + '<a id="a" href="#x">l</a><div id="t0" tabindex="0">t</div><div id="tm" tabindex="-1">t</div>'
      + '<span id="lb">From labelledby</span><div id="n1" aria-labelledby="lb" aria-label="AL"></div><div id="n2" aria-label=" AL "></div>'
      + '<p id="op" style="opacity:0">o</p><p id="ah" aria-hidden="true">h</p><p id="dn" style="display:none">n</p>'));
    await inject(h, page);
    const out = await page.evaluate(() => {
      const { aria, dom, text } = window.axe.commons;
      window.axe.setup();
      const el = (id: string): Element => document.getElementById(id) as Element;
      const vis = (id: string): boolean[] => [dom.isVisible(el(id)), dom.isVisible(el(id), true)];
      const result = {
        roleTypes: ['button', 'main', 'list', 'nope', null, el('i')].map((x) => aria.getRoleType(x)),
        implicit: ['b', 'd', 'a', 'i'].map((id) => aria.implicitRole(el(id))),
        label: ['n1', 'n2', 'd'].map((id) => aria.label(el(id))),
        focusable: ['b', 'd', 'tm', 't0'].map((id) => dom.isFocusable(el(id))),
        native: ['a', 't0', 'b'].map((id) => dom.isNativelyFocusable(el(id))),
        visible: { op: vis('op'), ah: vis('ah'), dn: vis('dn'), b: vis('b') },
        text: [text.accessibleText(el('i')), text.accessibleText(el('i'), { inControlContext: true })],
      };
      window.axe.teardown();
      let outside = '';
      try { aria.implicitRole(el('b')); } catch (e) { outside = (e as Error).message; }
      return { ...result, outside };
    });
    expect(out).toEqual({
      roleTypes: ['widget', 'landmark', 'structure', null, null, 'widget'],
      implicit: ['button', null, 'link', 'textbox'],
      label: ['From labelledby', 'AL', null],
      focusable: [true, false, true, true],
      native: [true, false, true],
      visible: { op: [false, true], ah: [true, false], dn: [false, false], b: [true, true] },
      text: ['L', ''],
      outside: 'Cannot get implicit role of a node outside the current scope.',
    });
  });
});

describe('plugins and externalAPIs', () => {
  it('registers a plugin, runs it and cleans up', async () => {
    const page = await h.open(doc('<p>x</p>'));
    await inject(h, page);
    const out = await page.evaluate(async () => {
      const axe = window.axe;
      const log: string[] = [];
      axe.registerPlugin({
        id: 'hello',
        run(this: { _registry: Record<string, { greet(): string }> }, id: unknown) { return this._registry[String(id)]?.greet(); },
        commands: [],
      });
      const plugin = axe.plugins.hello as { add(i: object): void; run(...a: unknown[]): unknown };
      plugin.add({ id: 'en', greet: () => 'hi', cleanup: (done: () => void) => { log.push('cleaned'); done(); } });
      const said = plugin.run('en');
      await new Promise<void>((resolve, reject) => axe.cleanup(resolve, reject));
      return { said, log };
    });
    expect(out).toEqual({ said: 'hi', log: ['cleaned'] });
  });

  it('waits for element internals before running, and rejects on timeout', async () => {
    const page = await h.open(doc('<p>x</p>'));
    await inject(h, page);
    const out = await page.evaluate(async () => {
      const axe = window.axe;
      let called = 0;
      axe.externalAPIs({ getElementInternals: () => { called++; return Promise.resolve([]); } });
      await axe.run({ runOnly: ['blink'] });
      axe.externalAPIs({ getElementInternals: () => new Promise(() => undefined), elementInternalsTimeout: 20 });
      let msg = '';
      try { await axe.run({ runOnly: ['blink'] }); } catch (e) { msg = (e as Error).message; }
      axe.externalAPIs({});
      await axe.run({ runOnly: ['blink'] });
      return { called, msg };
    });
    expect(out).toEqual({ called: 1, msg: 'Timeout called for elementInternals' });
  });
  it('getElementSource writes raw values and honours maxLength and attrLimit', async () => {
    const page = await h.open(doc('<p>x</p>'));
    await inject(h, page);
    const out = await page.evaluate(() => {
      const src = (attrs: [string, string][], opts?: { maxLength?: number; attrLimit?: number }): string => {
        const el = document.createElement('div');
        for (const [k, v] of attrs) el.setAttribute(k, v);
        el.textContent = 'y'.repeat(300);
        return window.axe.utils.getElementSource(el, opts) as string;
      };
      return [
        src([['id', 'a&b"c<d>']]),
        src([['a', '1'.repeat(200)], ['b', '2'.repeat(200)]], { attrLimit: 5 }),
        src([['a', '1'.repeat(30)], ['b', '2'.repeat(30)]], { maxLength: 60 }),
        src([['a', '1'.repeat(287)]]),
      ];
    });
    expect(out).toEqual([
      '<div id="a&b"c<d>">',
      '<div a="11111..." b="22222...">',
      '<div a="11111111111111111111..." ...>',
      '<div ...>',
    ]);
  });
});
