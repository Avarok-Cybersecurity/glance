// Who is taken to a finished run's result: only a visitor still waiting at the form.
import { describe, expect, it } from 'vitest';
import { spanInView, stillWaiting } from '../../src/web/reveal.js';

const waiting = { formInView: true, focusElsewhere: false, typed: false };

describe('stillWaiting', () => {
  it('is true at the form, and false once the visitor scrolled, focused or typed elsewhere', () => {
    expect(stillWaiting(waiting)).toBe(true);
    expect(stillWaiting({ ...waiting, formInView: false })).toBe(false);
    expect(stillWaiting({ ...waiting, focusElsewhere: true })).toBe(false);
    expect(stillWaiting({ ...waiting, typed: true })).toBe(false);
  });
});

describe('spanInView', () => {
  it('counts a partly visible span, not one wholly above or below the viewport', () => {
    expect(spanInView(-300, 10, 900)).toBe(true);
    expect(spanInView(890, 1400, 900)).toBe(true);
    expect(spanInView(-300, 0, 900)).toBe(false);
    expect(spanInView(900, 1400, 900)).toBe(false);
  });
});
