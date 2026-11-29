/** Interns strings so the core compares ids, not text. */
export class Interner {
  readonly strings: string[] = [];
  private readonly ids = new Map<string, number>();

  intern = (s: string): number => {
    const known = this.ids.get(s);
    if (known !== undefined) return known;
    const id = this.strings.length;
    this.strings.push(s);
    this.ids.set(s, id);
    return id;
  };
}
