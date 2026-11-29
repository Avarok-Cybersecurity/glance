/** Positions of an element among its DOM parent's element children, computed once per parent. */
export interface Position {
  nthChild: number;
  nthOfType: number;
  siblings: number;
  sameType: number;
}

export class SiblingIndex {
  private readonly byParent = new Map<Node, Map<Element, Position>>();

  of(el: Element): Position {
    const parent = el.parentNode;
    if (parent === null) return { nthChild: 1, nthOfType: 1, siblings: 1, sameType: 1 };
    let table = this.byParent.get(parent);
    if (table === undefined) {
      table = this.index(parent);
      this.byParent.set(parent, table);
    }
    const pos = table.get(el);
    if (pos === undefined) throw new Error('glance collector: element missing from its parent');
    return pos;
  }

  private index(parent: Node): Map<Element, Position> {
    const kids: Element[] = [];
    for (let c = parent.firstChild; c !== null; c = c.nextSibling) {
      if (c.nodeType === Node.ELEMENT_NODE) kids.push(c as Element);
    }
    const totals = new Map<string, number>();
    for (const k of kids) totals.set(k.localName, (totals.get(k.localName) ?? 0) + 1);
    const seen = new Map<string, number>();
    const table = new Map<Element, Position>();
    kids.forEach((k, i) => {
      const nthOfType = (seen.get(k.localName) ?? 0) + 1;
      seen.set(k.localName, nthOfType);
      const sameType = totals.get(k.localName) ?? 1;
      table.set(k, { nthChild: i + 1, nthOfType, siblings: kids.length, sameType });
    });
    return table;
  }
}
