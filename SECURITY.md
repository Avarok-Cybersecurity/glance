# Security Policy

## Supported versions

glance has not had a release yet. Until it does, fixes land on the default branch only.
After the first release, security fixes ship in the next patch release of the latest minor
version.

| Version | Supported |
|---|---|
| default branch (`main`) | yes |
| latest 0.x minor, once released | yes |
| anything else | no |

## Reporting a vulnerability

Please report privately, not in a public issue: open a private security advisory at
<https://github.com/Avarok-Cybersecurity/glance/security/advisories/new>.

Include the glance commit, the browser and version, how glance was loaded (injected
`source`, a `<script>` tag, a test framework), a minimal page and the `axe.run` call that
reproduce the problem, and what you observed. A reproducer is worth more than a description.

Expect an acknowledgement within a few days. Fixes are developed privately and disclosed
with the patched commit or release, crediting the reporter unless you prefer otherwise.

## Threat model

glance is a script injected into a page that is being tested. It runs with that page's
privileges in that page's JavaScript realm, reads the DOM, computed styles and layout, and
returns a results object. It makes no network requests of its own, stores nothing, and
does not modify the page. Pages under test are treated as untrusted input.

**In scope**: whatever the page under test contains, glance must not:

- execute script taken from the page's content (attribute values, text, styles, URLs);
- place page content into results in a form that becomes executable when the results are
  rendered as HTML by a standard reporter (for example, a broken `html` or `target` escape);
- send or accept frame messages outside the documented protocol: a frame or window not
  allowed by `allowedOrigins` must not be able to inject results, trigger commands or read
  results through the frame messenger;
- modify the page, its storage or its cookies;
- read beyond the wasm module's own memory, or hang or crash the tab on a finite page
  (unbounded loops, unbounded memory growth).

**Out of scope:**

- A page that defeats testing on purpose (overriding DOM APIs, `getComputedStyle` or
  `window.axe` before glance runs). glance trusts the realm it is injected into, as any
  in-page script must.
- Custom rules and checks passed to `axe.configure`: they are the caller's code and run with
  the page's privileges.
- Accessibility results that are wrong but harmless: report those as bugs.
- Behaviour that matches axe-core 4.14.1 and is documented as such in `docs/COMPAT.md`.
