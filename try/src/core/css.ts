// Rewrites the url() references and @import targets of a stylesheet, so a captured sheet points at
// captured copies. A small scanner, not a regular expression: comments and string literals are
// copied unchanged, so `content: "url(x)"` and commented-out rules are never rewritten.
//
// The address in a reference has its CSS escapes decoded before it is resolved against the
// sheet's URL (`url(a\ b.png)` names "a b.png"). References that are kept (data: URLs, fragment-only
// `#id` references, empty ones and addresses that do not parse) are copied exactly as written.

const IDENT_CHAR = /[A-Za-z0-9_\-\\]/;

interface Token {
  /** Index just past the token in the source. */
  end: number;
  /** The address it names, escapes decoded. */
  value: string;
}

/** Decodes one CSS escape starting at the backslash at `i`; returns the text and the index after it. */
function readEscape(css: string, i: number): [string, number] {
  const hex = /^[0-9A-Fa-f]{1,6}/.exec(css.slice(i + 1, i + 7));
  if (hex !== null) {
    let end = i + 1 + hex[0].length;
    if (/[ \t\n\f\r]/.test(css[end] ?? '')) end += css.startsWith('\r\n', end) ? 2 : 1;
    const cp = parseInt(hex[0], 16);
    return [cp === 0 || cp > 0x10ffff || (cp >= 0xd800 && cp <= 0xdfff) ? '�' : String.fromCodePoint(cp), end];
  }
  const next = css[i + 1];
  if (next === undefined) return ['', i + 1];
  if (next === '\n' || next === '\f') return ['', i + 2];
  if (next === '\r') return ['', css.startsWith('\r\n', i + 1) ? i + 3 : i + 2];
  return [next, i + 2];
}

/** A quoted string at `i` (css[i] is the quote). */
function readString(css: string, i: number): Token {
  const quote = css[i];
  let value = '';
  let j = i + 1;
  while (j < css.length) {
    const ch = css[j];
    if (ch === quote) return { end: j + 1, value };
    if (ch === '\n') return { end: j, value };
    if (ch === '\\') {
      const [text, after] = readEscape(css, j);
      value += text;
      j = after;
      continue;
    }
    value += ch;
    j++;
  }
  return { end: j, value };
}

const skipSpace = (css: string, i: number): number => {
  let j = i;
  while (/[ \t\n\f\r]/.test(css[j] ?? '')) j++;
  return j;
};

/** The argument of a url( whose `(` is at `open`; undefined when there is no closing parenthesis. */
function readUrl(css: string, open: number): Token | undefined {
  let j = skipSpace(css, open + 1);
  const first = css[j];
  if (first === '"' || first === "'") {
    const str = readString(css, j);
    j = skipSpace(css, str.end);
    return css[j] === ')' ? { end: j + 1, value: str.value } : undefined;
  }
  let value = '';
  while (j < css.length) {
    const ch = css[j];
    if (ch === ')') return { end: j + 1, value: value.trimEnd() };
    if (ch === '\\') {
      const [text, after] = readEscape(css, j);
      value += text;
      j = after;
      continue;
    }
    value += ch;
    j++;
  }
  return undefined;
}

/** `value` as a quoted CSS url() with `"`, `\` and line breaks escaped. */
function quoteUrl(value: string): string {
  const escaped = value.replace(/["\\\n\r\f]/g, (c) => (c === '"' || c === '\\' ? `\\${c}` : `\\${c.charCodeAt(0).toString(16)} `));
  return `url("${escaped}")`;
}

function replacement(value: string, base: URL, map: (absolute: string) => string): string | undefined {
  const trimmed = value.trim();
  if (trimmed === '' || trimmed.startsWith('#') || /^data:/i.test(trimmed)) return undefined;
  let absolute: string;
  try {
    absolute = new URL(trimmed, base).href;
  } catch {
    return undefined;
  }
  return quoteUrl(map(absolute));
}

const startsWithCi = (css: string, i: number, word: string): boolean => css.slice(i, i + word.length).toLowerCase() === word;

/** The end of a comment starting at `i`. */
const commentEnd = (css: string, i: number): number => {
  const close = css.indexOf('*/', i + 2);
  return close < 0 ? css.length : close + 2;
};

/**
 * `css` with every url(...) and @import target resolved against `base` and replaced by
 * url("<map(absolute)>"). An error thrown by `map` propagates.
 */
export function rewriteCssUrls(css: string, base: URL, map: (absolute: string) => string): string {
  let out = '';
  let i = 0;
  while (i < css.length) {
    const ch = css[i] ?? '';
    if (ch === '/' && css[i + 1] === '*') {
      const end = commentEnd(css, i);
      out += css.slice(i, end);
      i = end;
    } else if (ch === '"' || ch === "'") {
      const end = readString(css, i).end;
      out += css.slice(i, end);
      i = end;
    } else if (ch === '\\') {
      const end = Math.min(i + 2, css.length);
      out += css.slice(i, end);
      i = end;
    } else if (ch === '@' && startsWithCi(css, i, '@import') && !IDENT_CHAR.test(css[i + 7] ?? '')) {
      let j = i + 7;
      for (;;) {
        const k = skipSpace(css, j);
        if (css.startsWith('/*', k)) j = commentEnd(css, k);
        else {
          j = k;
          break;
        }
      }
      out += css.slice(i, j);
      i = j;
      if (css[j] === '"' || css[j] === "'") {
        const str = readString(css, j);
        out += replacement(str.value, base, map) ?? css.slice(j, str.end);
        i = str.end;
      }
    } else if ((ch === 'u' || ch === 'U') && startsWithCi(css, i, 'url(') && !IDENT_CHAR.test(css[i - 1] ?? '')) {
      const token = readUrl(css, i + 3);
      if (token === undefined) {
        out += css.slice(i);
        i = css.length;
      } else {
        out += replacement(token.value, base, map) ?? css.slice(i, token.end);
        i = token.end;
      }
    } else {
      out += ch;
      i++;
    }
  }
  return out;
}
