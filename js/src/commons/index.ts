// The documented axe.commons members (api-utils.md). The DOM ones are pure functions of the
// live DOM; the ones that need the core's facts answer for a row of the tree axe.setup built.
import type { Engine } from '../api/core-types.js';
import type { TreeState } from '../utils/tree-state.js';

const isSlot = (n: Node | null): n is HTMLSlotElement =>
  n !== null && n.nodeType === Node.ELEMENT_NODE && (n as Element).localName === 'slot'
  && (n as Element).getRootNode() instanceof ShadowRoot;

/** The parent in the flattened tree: slots give way to what they render, shadow roots to hosts. */
export function getComposedParent(el: Node): Node | null {
  const slot = (el as Element | Text).assignedSlot ?? null;
  if (slot !== null) return getComposedParent(slot);
  const p = el.parentNode;
  if (p === null) return null;
  if (p.nodeType === Node.DOCUMENT_FRAGMENT_NODE) return (p as ShadowRoot).host ?? null;
  if (isSlot(p)) return getComposedParent(p);
  return p;
}

export function getRootNode(el: Node): Document | ShadowRoot {
  const root = el.getRootNode();
  if (root.nodeType === Node.DOCUMENT_NODE) return root as Document;
  if (root.nodeType === Node.DOCUMENT_FRAGMENT_NODE && (root as ShadowRoot).host !== undefined) return root as ShadowRoot;
  return el.ownerDocument ?? (el as Document);
}

const OUTSIDE = 'Cannot get implicit role of a node outside the current scope.';

export function makeCommons(tree: TreeState, engine: () => Engine) {
  const at = (node: unknown, message: string, kind: 'Error' | 'TypeError') => {
    const c = tree.require(message, kind);
    const actual = typeof node === 'object' && node !== null && 'actualNode' in node ? (node as { actualNode: Node }).actualNode : node as Node;
    const row = c.collected.rows.get(actual);
    if (row === undefined) throw kind === 'TypeError' ? new TypeError(message) : new Error(message);
    return { c, row };
  };
  const tt = 'glance: commons need a tree; call axe.setup() first';
  return {
    aria: {
      getRoleType(x: unknown): string | null {
        if (x === null || x === undefined) return null;
        if (typeof x === 'string') return engine().roleTypeOf(x) ?? null;
        const { c, row } = at(x, tt, 'TypeError');
        return engine().commonsRoleType(c.packed, c.host, row) ?? null;
      },
      implicitRole(el: unknown): string | null {
        const { c, row } = at(el, OUTSIDE, 'Error');
        return engine().commonsImplicitRole(c.packed, c.host, row) ?? null;
      },
      label(el: unknown): string | null {
        const { c, row } = at(el, tt, 'TypeError');
        return engine().commonsAriaLabel(c.packed, c.host, row) ?? null;
      },
    },
    dom: {
      getComposedParent,
      getRootNode,
      isFocusable(el: unknown): boolean {
        const { c, row } = at(el, tt, 'TypeError');
        return engine().commonsIsFocusable(c.packed, c.host, row);
      },
      isNativelyFocusable(el: unknown): boolean {
        const { c, row } = at(el, tt, 'TypeError');
        return engine().commonsIsNativelyFocusable(c.packed, c.host, row);
      },
      isVisible(el: unknown, screenReader?: boolean): boolean {
        const { c, row } = at(el, tt, 'TypeError');
        return engine().commonsIsVisible(c.packed, c.host, row, screenReader === true);
      },
    },
    text: {
      accessibleText(el: unknown, options?: { inControlContext?: boolean; inLabelledByContext?: boolean }): string {
        const { c, row } = at(el, tt, 'TypeError');
        const o = { inControlContext: options?.inControlContext === true, inLabelledByContext: options?.inLabelledByContext === true };
        return engine().commonsAccessibleText(c.packed, c.host, row, JSON.stringify(o));
      },
    },
  };
}
