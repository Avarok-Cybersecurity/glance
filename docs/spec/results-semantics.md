# Results: outcomes, impacts, check lists, ordering, messages

All rules in this file were derived from black-box runs of custom rules whose checks return
values chosen per element (probe `agg.mjs`, `agg2.mjs`–`agg4.mjs`), and confirmed on built-in rules.

## Check values

A check evaluated on a node yields `true`, `false` or `undefined` ("cannot tell"). Its meaning
depends on the list it is in:

| List | `true` | `false` | `undefined` |
|---|---|---|---|
| `any` | pass | fail | cantTell |
| `all` | pass | fail | cantTell |
| `none` | **fail** | **pass** | cantTell |

## Group status

- `any`: **pass** if at least one check passed; otherwise **cantTell** if at least one is
  cantTell; otherwise **fail**. An empty `any` passes.
- `all`: **fail** if any check failed; otherwise **cantTell** if any is cantTell; otherwise
  **pass**.
- `none`: same as `all`, using the `none` mapping above.

## Node outcome

**failed** (violation) if any group failed; else **cantTell** (incomplete) if any group is
cantTell; else **passed**. Disabled checks (`enabled: false`) are dropped before this.

`reviewOnFail: true` on a rule turns every *fail* into *cantTell*, so such a rule never produces
violations: nodes that would fail are `incomplete` (**obs**).

## Which checks are listed on a node

Let O be the node outcome. For each list:

- `all` and `none`: list the checks whose own mapped value equals O.
- `any`: if the `any` group's status equals O, list the `any` checks whose value equals O;
  otherwise list none.
- With `reviewOnFail`, checks whose value is fail count as cantTell for this purpose.

Lists keep the rule's declared check order. Examples (`a1 a2 | l1 l2 | n1 n2` values; t=true,
f=false, u=undefined; **obs**):

| any | all | none | outcome | listed any | listed all | listed none |
|---|---|---|---|---|---|---|
| t t | t t | f f | passed | a1 a2 | l1 l2 | n1 n2 |
| t f | t t | f f | passed | a1 | l1 l2 | n1 n2 |
| t t | t t | t f | failed | — | — | n1 |
| t t | f t | t f | failed | — | l1 | n1 |
| t t | u t | f f | cantTell | — | l1 | — |
| u f | t t | f f | cantTell | a1 | — | — |
| u f | f t | f f | failed | — (any group is cantTell) | l1 | — |
| f f | u t | u f | failed | a1 a2 | — | — |
| u t | t t | u f | cantTell | — (any passed) | — | n1 |
| f f | t t | f f (reviewOnFail) | cantTell | a1 a2 | — | — |
| u f | t t | f f (reviewOnFail) | cantTell | a1 a2 | — | — |

Built-in example (**obs**): `<img src="a.png">` fails `image-alt` and lists all five `any`
checks (`has-alt`, `aria-label`, `aria-labelledby`, `non-empty-title`, `presentational-role`);
`<img src="b.png" alt="ok">` passes and lists `any: [has-alt]`, `none: [alt-space-value]`.

## Impacts

- **Check impact** = rule impact if the rule defines one, else the check's metadata impact, else
  absent.
- **Node impact** = `null` for passed nodes; otherwise the highest impact among the checks listed
  on the node (order `minor` < `moderate` < `serious` < `critical`); `null` if none has one.
- **Rule impact** (same value in every group of that rule): the highest node impact among its
  **failed** nodes if it has any; otherwise the highest among its **cantTell** nodes; otherwise
  `null`. Incomplete nodes do not raise the impact of a rule that has violations (**obs**: failed
  nodes `minor`, a cantTell node `moderate` → rule impact `minor` in all groups).
- With built-in rules every check carries the rule impact, so a failing node's impact equals the
  rule's documented impact.

## Rule-level result (raw reporter)

`failed` if any node failed; else `cantTell` if any node is cantTell; else `passed` if any node
passed; else `inapplicable`.

## When `incomplete` is produced

1. A check returned `undefined` and no group failed (the usual case: the engine could not decide,
   e.g. `color-contrast` over a background image reports `data.messageKey: 'bgImage'`).
2. A rule has `reviewOnFail` and a node would fail.
3. A check or `matches` function threw (`results-shape.md` § error).
4. A rule references a check that does not exist (it errors, then case 3).
5. `frame-tested` for frames that could not be tested.

## Ordering

- **Rules** within each group: registry order, i.e. the order of `getRules()` (built-ins first in
  the order of `rules-metadata.md`, then custom rules in the order added), except that rules
  depending on preloaded assets (`no-autoplay-audio`, `css-orientation-lock`) come after all
  others (**obs**). The registry order is the ascending order of rule ids compared as if each id
  were followed by `.`: so `aria-valid-attr-value` precedes `aria-valid-attr`, and
  `color-contrast-enhanced` precedes `color-contrast`.
- **Groups**: object key order `inapplicable, passes, incomplete, violations`.
- **Nodes** within a rule: document order of the flattened tree; elements inside a frame are
  placed at the position of their frame element; shadow-DOM content at its host's position
  (**obs**, `results-selectors.md` examples).
- **Checks** within `any`/`all`/`none`: the rule's declared order.

## failureSummary (v1)

Built only for failed and cantTell nodes from the listed checks' messages:

```
<header-all>\n  <msg>\n  <msg>…  [\n\n<header-any>\n  <msg>…]
```

- The "fix all" section lists messages of listed `none` checks first, then listed `all` checks
  (**obs** `F-n1, F-n2, F-l1, F-l2`). The "fix any" section lists listed `any` messages. Sections
  are omitted when empty; "all" comes before "any", separated by a blank line.
- Each message line is indented two spaces.
- `<header-all>` and `<header-any>` are short locale strings telling the reader to fix,
  respectively, every one or at least one of the items that follow (English default: a sentence
  of the form "Fix … of the following:"). They come from the locale's `failureSummaries`
  (`any`/`none`-and-`all`) entries and can be replaced with `configure({ locale })`.

## Message templates

Check messages, `failureSummaries` and locale strings use this syntax (docs):

- `${data}` — the data value when it is a string, number or boolean;
- `${data.prop}` — a property of object data;
- `{ singular, plural }` message objects — chosen by the length of array data; `${data.values}`
  is the array joined with `", "`;
- `{ default, <key>: … }` message objects — chosen by `data.messageKey`, falling back to
  `default`.

The default (English) message texts belong to the reference package's locale data and are not
reproduced here; an implementation supplies its own wording.

## Duplicates

The API docs state results are de-duplicated so an element is not reported twice for one rule
(not separately probed). When `after` steps reduce results (the developer guide's example: the
duplicate-id check keeps one result per duplicated value), only the kept nodes appear.
