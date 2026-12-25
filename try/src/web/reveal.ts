// Taking the visitor to a finished run's result, unless they have moved on while it ran. Below a
// form as tall as this one, results that appear out of sight look like nothing happened.

/** What the visitor did while the run went on. */
export interface Visitor {
  readonly formInView: boolean;
  /** Focus is on something outside the form's panel. */
  readonly focusElsewhere: boolean;
  /** They typed in the form again: the next address, perhaps. */
  readonly typed: boolean;
}

export const stillWaiting = (v: Visitor): boolean => v.formInView && !v.focusElsewhere && !v.typed;

/** Whether any of the span from `top` to `bottom` (viewport coordinates) is visible. */
export const spanInView = (top: number, bottom: number, viewportHeight: number): boolean => bottom > 0 && top < viewportHeight;

export interface RevealParts {
  readonly form: HTMLFormElement;
  /** The last thing shown under the form while a run goes on. */
  readonly progress: HTMLElement;
  readonly results: HTMLElement;
  readonly heading: HTMLElement;
}

export class Reveal {
  #typed = false;

  constructor(private readonly parts: RevealParts) {
    parts.form.addEventListener('input', () => { this.#typed = true; });
  }

  runStarted(): void {
    this.#typed = false;
  }

  /** Scrolls the results into view (at once with reduced motion) and focuses their heading. */
  runEnded(): void {
    if (!stillWaiting(this.visitor())) return;
    this.parts.heading.focus({ preventScroll: true });
    const still = matchMedia('(prefers-reduced-motion: reduce)').matches;
    this.parts.results.scrollIntoView({ behavior: still ? 'instant' : 'smooth', block: 'start' });
  }

  private visitor(): Visitor {
    const { form, progress } = this.parts;
    const active = document.activeElement;
    return {
      formInView: spanInView(form.getBoundingClientRect().top, progress.getBoundingClientRect().bottom, window.innerHeight),
      focusElsewhere: active !== null && active !== document.body && !form.contains(active),
      typed: this.#typed,
    };
  }
}
