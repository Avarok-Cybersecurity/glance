# aria-hidden-body and aria-hidden-focus

Notation: rules-aria-00-conventions.md.

## aria-hidden-body

- Tags: `cat.aria, wcag2a, wcag131, wcag412, EN-301-549, EN-9.1.3.1, EN-9.4.1.2, RGAAv4,
  RGAA-10.8.1`
- Impact: critical. Enabled. WCAG 1.3.1, 4.1.2. No ACT id.

### Applicability
The document's `body` element, always (it is selected even with no `aria-hidden` attribute; the
selection does not depend on visibility).

### Check `aria-hidden-body` (any)
Fails when `body` has `aria-hidden` whose value, ASCII case-insensitively, is `true`. Any other
value (absent, `false`, empty, `foo`) passes. `aria-hidden="true"` on the `html` element is not
considered. data: null.

### Outcome
V (critical) on failure; otherwise P with target `["body"]`.

### Black-box cases (full documents)
| # | Input | Outcome |
|---|---|---|
| 1 | `<body aria-hidden=true><p>a</p></body>` | V ["body"] imp=critical any[aria-hidden-body] |
| 2 | `<body aria-hidden=false>…` | P any[aria-hidden-body] |
| 3 | `<body><p>a</p></body>` (no attribute) | P |
| 4 | `<body aria-hidden=TRUE>…` | V |
| 5 | `<body aria-hidden="">…` | P |
| 6 | `<html lang=en aria-hidden=true>…<body>…` | P |
| 7 | `<body aria-hidden=foo>…` | P |

Note: the WAI-ARIA 1.2 value of `aria-hidden` is the token `true` and HTML enumerated values are
case-insensitive, so case 4 is correct; contrast aria-hidden-focus below.

## aria-hidden-focus

- Tags: `cat.name-role-value, wcag2a, wcag412, TTv5, TT6.a, EN-301-549, EN-9.4.1.2, RGAAv4,
  RGAA-10.8.1`
- Impact: serious. Enabled. WCAG 4.1.2. ACT `6cfa84` (element with aria-hidden has no
  focusable content).

### Applicability
Elements whose `aria-hidden` attribute is exactly the string `true` (case-sensitive:
`aria-hidden="TRUE"` is N/A), that are not themselves inside another `aria-hidden="true"`
element (only the outermost is selected, case 7). `body` is selectable. A container with
`display:none` is still selected (and passes, case 20).

### Checks (all)
The subtree of the selected element (the element itself included, open shadow roots included)
is searched for **focusable** elements: rendered (not `display:none`, not `visibility:hidden`),
not inert, not disabled (a `disabled` form control or one inside a disabled `fieldset` is not
focusable), and either natively focusable or with a `tabindex`. `contenteditable` hosts were not
counted (case 18). `aria-hidden="false"` inside does not reset anything (case 8).

| Check | Fails when | relatedNodes |
|---|---|---|
| `focusable-disabled` | a focusable element that can be disabled (button, input, select, textarea, …) is in the tab order (`tabindex` not negative) | those elements |
| `focusable-not-tabbable` | a focusable element that cannot be disabled (a[href], summary, element with `tabindex=0`, …) is in the tab order | those elements |
| `focusable-modal-open` | an open dialog exists anywhere and there are tabbable elements in the subtree; result incomplete | the tabbable elements |

Focus handlers (black-box: conformance/cases/aria-hidden-focus/44-focus-handler.html): when
every element `focusable-disabled` (or `focusable-not-tabbable`) finds has an `onfocus`
attribute, empty value included, that check is incomplete rather than failed, with those
elements related; `onblur`, `onfocusin` or a handler on an ancestor do not count. If any found
element lacks one the check fails and relates all of them. A check that only reviews does not
contribute related nodes to a violation reported by the other check.

An **open dialog** here is any element, the aria-hidden subtree included, that is visible on
screen (concepts-visibility.md §3: `opacity:0`, a clip to nothing, or a position off the left
or top edge disqualify it; an empty box or one right of the fold does not) and is one of:
an open `<dialog>`; an element whose `role` attribute is exactly `dialog` (case-sensitive, no
surrounding spaces or other tokens); an element whose `aria-modal` attribute is exactly `true`,
whatever its role or lack of one (`role=button aria-modal=true` counts, `aria-modal=TRUE` does
not). `role=alertdialog` without `aria-modal=true` does not count (black-box:
conformance/cases/aria-hidden-focus/40-aria-modal-any-role.html to 43-aria-modal-right-of-fold.html).

Elements with `tabindex="-1"` are focusable but not tabbable and never fail. data: null for all
three checks.

When a modal opened with `showModal()` makes the page inert, the content behind it is inert and
the rule passes (case 21).

### Outcome
- I when `focusable-modal-open` applies (an open dialog exists and tabbable content is present).
- Otherwise V (serious) when either of the other two checks fails; both may be listed (case 24).
- Otherwise P listing the three checks.

### Black-box cases
| # | Input | Outcome |
|---|---|---|
| 1 | `<div aria-hidden=true><button>a</button></div>` | V div imp=serious all[focusable-disabled rel=[["button"]]] |
| 2 | `<div aria-hidden=true><button tabindex=-1>a</button></div>` | P all[focusable-modal-open; focusable-disabled; focusable-not-tabbable] |
| 3 | `<div aria-hidden=true><p>a</p></div>` | P |
| 4 | `<a href=# aria-hidden=true>a</a>` | V a all[focusable-not-tabbable rel=[["a"]]] |
| 5 | `<div aria-hidden=true><button disabled>a</button></div>` | P |
| 6 | `<div aria-hidden=true><button style=display:none>a</button></div>` | P |
| 7 | `<div aria-hidden=true><div aria-hidden=true><input></div></div>` | V target ["body > div"] only, rel [["input"]] |
| 8 | `<div aria-hidden=true><div aria-hidden=false><button>a</button></div></div>` | V focusable-disabled |
| 9 | `<div aria-hidden=true><fieldset disabled><input></fieldset></div>` | P |
| 10 | `<div aria-hidden=true><div tabindex=0>a</div></div>` | V focusable-not-tabbable |
| 11 | `<div aria-hidden=true inert><button>a</button></div>` | P |
| 12 | `<div aria-hidden=true><a href=# tabindex=-1>a</a><input tabindex=-1></div>` | P |
| 13 | `<body aria-hidden=true><button>a</button></body>` | V ["body"] focusable-disabled |
| 14 | `<div aria-hidden=true id=h></div>`, shadow `<button>x</button>` | V ["#h"] rel [[["#h","button"]]] |
| 15 | `<div aria-hidden=true><details><summary>s</summary>c</details></div>` | V focusable-not-tabbable rel [["summary"]] |
| 16 | `<div aria-hidden=true><button style=visibility:hidden>a</button></div>` | P |
| 17 | `<div aria-hidden=TRUE><button>a</button></div>` | N/A |
| 18 | `<div aria-hidden=true><div contenteditable>x</div></div>` | P |
| 19 | `<div aria-hidden=true><button aria-disabled=true>a</button></div>` | V (aria-disabled does not remove focus) |
| 20 | `<div aria-hidden=true style=display:none><button>a</button></div>` | P |
| 21 | case 1 plus `<dialog id=d><button>ok</button></dialog>`, setup `d.showModal()` | P |
| 22 | case 1 plus `<div role=dialog aria-modal=true aria-label=d><button>ok</button></div>` | I all[focusable-modal-open rel=[["div[aria-hidden=\"true\"] > button"]]] |
| 23 | `<div aria-hidden=true><a href=#>a</a></div><dialog open><button>ok</button></dialog>` | I focusable-modal-open rel [["a"]] |
| 24 | `<div aria-hidden=true><a href=#>a</a><input></div>` | V all[focusable-disabled rel=[["input"]]; focusable-not-tabbable rel=[["a"]]] |
| 40 | case 1 plus `<div aria-modal=true>x</div>` (no role) | I |
| 41 | case 1 plus `<div role=alertdialog aria-label=d>x</div><div role="DIALOG foo" aria-label=e>x</div>` | V |
| 42 | case 1 plus a `role=dialog` with `opacity:0`, a `<dialog open>` at `left:-9999px`, an `aria-modal=true` clipped to nothing | V |
| 43 | case 1 plus `<div role=button aria-modal=true style="position:absolute;left:2000px">` | I |

### Deviations from ACT 6cfa84
- ARIA token values are compared ASCII case-insensitively in HTML (aria-hidden-body honours
  this), so `aria-hidden="TRUE"` hides content; this rule's selection is case-sensitive and
  skips it (case 17).
- ACT considers elements in sequential focus navigation; axe additionally treats an open
  non-modal `<dialog open>` as a reason to downgrade to review (case 23).
- `contenteditable` content is focusable in browsers but was not reported (case 18).
