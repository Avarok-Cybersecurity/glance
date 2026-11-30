import { describe, expect, it } from 'vitest';
import { parseRule } from './cases.mjs';

const RULE = `---
id: abc123
name: Thing has a name
rules_format: 1.1
---

## Test Cases

### Passed

#### Passed Example 1

Some prose with \`code\`.

\`\`\`html
<button>Go</button>
\`\`\`

#### Passed Example 2

\`\`\`svg
<svg xmlns="http://www.w3.org/2000/svg"></svg>
\`\`\`

### Failed

#### Failed Example 1

\`\`\`html
<button></button>
\`\`\`

### Inapplicable

#### Inapplicable Example 1

\`\`\`html
<div>x</div>
\`\`\`
`;

describe('parseRule', () => {
  it('reads the id and every example with its expectation, number, language and code', () => {
    const r = parseRule(RULE, 'thing-abc123.md');
    expect(r.id).toBe('abc123');
    expect(r.name).toBe('Thing has a name');
    expect(r.cases.map((c) => [c.expected, c.n, c.lang, c.code])).toEqual([
      ['passed', 1, 'html', '<button>Go</button>'],
      ['passed', 2, 'svg', '<svg xmlns="http://www.w3.org/2000/svg"></svg>'],
      ['failed', 1, 'html', '<button></button>'],
      ['inapplicable', 1, 'html', '<div>x</div>'],
    ]);
  });

  it('fails fast on a rule without front-matter id', () => {
    expect(() => parseRule('# nothing', 'x.md')).toThrow(/x\.md: no front-matter id/);
  });

  it('fails fast on an example heading with no code block', () => {
    const broken = RULE.replace('```html\n<button></button>\n```', 'no code');
    expect(() => parseRule(broken, 'x.md')).toThrow(/x\.md: Failed Example 1 has no code block/);
  });
});
