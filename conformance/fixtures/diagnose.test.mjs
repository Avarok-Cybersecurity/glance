import { describe, expect, it } from 'vitest';
import { glanceDiagnostics } from './diagnose.mjs';

const SECRET = 'SECRET-MARKUP';

/** A glance node carrying markup and data values that must never be printed. */
function node(target, checks) {
  const c = (id, data) => ({
    id,
    data,
    impact: 'serious',
    message: `message ${SECRET}`,
    relatedNodes: [{ html: `<b>${SECRET}</b>`, target: [`#${SECRET}`] }],
  });
  return {
    target,
    html: `<div id="x">${SECRET}</div>`,
    failureSummary: `Fix: ${SECRET}`,
    impact: 'serious',
    any: (checks.any ?? []).map(([id, data]) => c(id, data)),
    all: (checks.all ?? []).map(([id, data]) => c(id, data)),
    none: (checks.none ?? []).map(([id, data]) => c(id, data)),
  };
}

const results = {
  violations: [{ id: 'label', description: SECRET, nodes: [node(['#a'], {
    any: [['explicit-label', { explicitLabel: SECRET }], ['aria-label', null]],
    none: [['hidden-explicit-label', { messageKey: 'hidden', label: SECRET }]],
  })] }],
  passes: [{ id: 'label', nodes: [node(['#b'], { any: [['implicit-label', { implicitLabel: SECRET }]] })] }],
  incomplete: [{ id: 'label', nodes: [node(['#c'], { any: [['x', { messageKey: `<${SECRET}>` }]] })] }],
  inapplicable: [],
  // A reference result smuggled into the same object must not be read either.
  reference: { violations: [{ id: 'label', nodes: [node(['#a'], { any: [['ref-check', null]] })] }] },
};

describe('glanceDiagnostics', () => {
  const expected = { violations: [['#b'], ['#d']], passes: [['#a']], incomplete: [['#c']] };
  const lines = glanceDiagnostics(expected, results, 'label');
  const text = lines.join('\n');

  it('prints check ids, outcomes and bare message keys for every mismatched node', () => {
    expect(lines).toEqual([
      '["#a"]: violations any=[explicit-label:fail,aria-label:fail] all=[] none=[hidden-explicit-label:fail key=hidden]',
      '["#b"]: passes any=[implicit-label:pass] all=[] none=[]',
      '["#d"]: not reported (inapplicable)',
    ]);
  });

  it('never prints node markup, data values, messages or any reference field', () => {
    expect(text).not.toContain(SECRET);
    expect(text).not.toContain('<');
    expect(text).not.toContain('ref-check');
  });

  it('drops a message key that is not a bare identifier', () => {
    const only = glanceDiagnostics({ passes: [['#c']] }, results, 'label').join('\n');
    expect(only).toContain('x:cantTell');
    expect(only).not.toContain('key=');
  });
});
