# Media rules: audio-caption, video-caption, no-autoplay-audio

Notation: rules-visual-00-conventions.md. Network was blocked, so `src="v.mp4"` media never
loads; durations were produced with self-generated silent 8 kHz PCM WAV data URIs of 2 s and
5 s (`W2`, `W5`), waiting 0.5-1.5 s after load before running.

## video-caption

critical; `cat.text-alternatives, wcag2a, wcag122, section508, section508.22.a, TTv5, TT17.a,
EN-301-549, EN-9.1.2.2, RGAAv4, RGAA-4.3.1`; WCAG 1.2.2 Captions (Prerecorded); ACT eac66b.
`none: [caption]`, data null.
**Applicability:** rendered `<video>` elements not aria-hidden (`display:none` and
`aria-hidden="true"` → NA). Having a source is not required; `muted` does not exclude.
**Check `caption`:** fires (the node is **incomplete**) unless the element has a `<track>` child
whose `kind` is `captions` (case-insensitive). `subtitles`, `descriptions` and a `track`
without `kind` (which defaults to subtitles) do not satisfy it. The rule never produces a
violation: missing captions are "needs review". Pass when a captions track exists.
**Facts:** DOM (`track` children and `kind`), visibility, aria-hidden.

| # | body | out |
|---|---|---|
| 1 | `<video src="v.mp4" controls></video>` | I |
| 2 | + `<track kind="captions" src="c.vtt">` | P |
| 3 | `kind="subtitles"`; `<track>` without kind | I |
| 4 | `muted` video, no track | I |
| 5 | `<video controls>` without src | I |
| 6 | `display:none`; `aria-hidden="true"` | NA |

## audio-caption

critical; `cat.time-and-media, wcag2a, wcag121, EN-301-549, EN-9.1.2.1, section508,
section508.22.a, deprecated` (off by default; runs when selected by id); WCAG 1.2.1; ACT 2eb176,
afb423. `none: [caption]`, same check and outcomes as video-caption.
**Applicability:** every `<audio>` element, including one without `controls` (which the
browser does not render): visibility is not required here.

| # | body | out |
|---|---|---|
| 1 | `<audio src="a.mp3" controls></audio>` | I |
| 2 | + `<track kind="captions">` | P |
| 3 | + `<track kind="CAPTIONS">` | P |
| 4 | `kind="subtitles"`; `kind="descriptions"` | I |
| 5 | `<audio src="a.mp3"></audio>` (no controls) | I |

## no-autoplay-audio

moderate; `cat.time-and-media, wcag2a, wcag142, TTv5, TT2.a, EN-301-549, EN-9.1.4.2, ACT,
RGAAv4, RGAA-4.10.1`; WCAG 1.4.2 Audio Control; ACT 80f0bf. `all: [no-autoplay-audio]`, data
null. Check option `allowedDuration` (seconds, default 3).
**Applicability:** `<audio>` or `<video>` with the `autoplay` attribute, a media source (`src`
or a `<source>` child), not `muted`, and not paused. Observed: an element without any source
is NA; `muted` → NA; no `autoplay` → NA; an element carrying a (non-standard) `paused`
attribute was NA in two runs (ambiguous whether the attribute or the playback state was read).
**Check:** needs the media's duration, so media metadata must have loaded:
- pass when the element has `controls`;
- pass when the playable duration is ≤ `allowedDuration`: the file's duration, or the span of a
  media-fragment `#t=start,end` on the source URL (`W5#t=0,2` passes);
- `loop` makes any duration unbounded (2 s looped → not pass);
- otherwise the result is **incomplete** (never violation): 5 s autoplay without controls.
**Outcome:** pass or incomplete; impact `moderate` on incompletes.
**Facts:** DOM attributes (autoplay, muted, loop, controls, src, `<source>`), Media (duration,
paused, currentSrc with fragment).

| # | body | out |
|---|---|---|
| 1 | `<audio autoplay></audio>` | NA |
| 2 | `<audio autoplay src=W5>` | I |
| 3 | `<audio autoplay src=W2>` | P |
| 4 | `<audio autoplay controls src=W5>` | P |
| 5 | `<audio autoplay muted src=W5>` | NA |
| 6 | `<audio autoplay loop src=W2>` | I |
| 7 | `<audio src=W5>` (no autoplay) | NA |
| 8 | `<audio autoplay paused src=W5>` | NA (ambiguous) |
| 9 | `<audio autoplay src="W5#t=0,2">` | P |
| 10 | `W5` with `allowedDuration:10` | P |
| 11 | `<video autoplay src=W5>` | I |
| 12 | `<audio autoplay><source src=W5></audio>` | I |
