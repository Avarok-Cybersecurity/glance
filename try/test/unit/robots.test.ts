import { describe, expect, it } from 'vitest';
import { TRY } from '../../src/core/config.js';
import { isAllowed, normalisePath, parseRobots, robotsFromStatus } from '../../src/core/robots.js';

const AGENT = TRY.crawl.robotsAgent;

describe('parseRobots', () => {
  it('prefers the group naming the agent over *', () => {
    const rules = parseRobots('User-agent: *\nDisallow: /\n\nUser-agent: GlanceTryNow\nDisallow: /private\n', AGENT);
    expect(rules).toEqual({ allow: [], disallow: ['/private'] });
    expect(isAllowed(rules, '/')).toBe(true);
    expect(isAllowed(rules, '/private/x')).toBe(false);
  });

  it('falls back to * when no group names the agent', () => {
    const rules = parseRobots('User-agent: OtherBot\nDisallow: /\n\nUser-agent: *\nDisallow: /tmp\n', AGENT);
    expect(rules.disallow).toEqual(['/tmp']);
  });

  it('matches the agent case-insensitively by product token', () => {
    expect(parseRobots('user-agent: glancetrynow/2.0\ndisallow: /a\n', AGENT).disallow).toEqual(['/a']);
    expect(parseRobots('USER-AGENT: GLANCETRYNOW\nDISALLOW: /b\n', 'GlanceTryNow/1.0 (+https://x)').disallow).toEqual(['/b']);
  });

  it('shares one group among consecutive user-agent lines and merges matching groups', () => {
    const text = 'User-agent: a\nUser-agent: GlanceTryNow\nDisallow: /one\n\nUser-agent: b\nDisallow: /b\n\nUser-agent: glancetrynow\nAllow: /two\nDisallow: /three\n';
    expect(parseRobots(text, AGENT)).toEqual({ allow: ['/two'], disallow: ['/one', '/three'] });
  });

  it('ignores comments, other directives, rules before any group, BOM and CRLF', () => {
    const text = '﻿Disallow: /orphan\r\n# comment\r\nUser-agent: * # all\r\nCrawl-delay: 10\r\nSitemap: https://x/s.xml\r\nDisallow: /x # note\r\n';
    expect(parseRobots(text, AGENT)).toEqual({ allow: [], disallow: ['/x'] });
  });

  it('treats an empty disallow as no rule', () => {
    const rules = parseRobots('User-agent: *\nDisallow:\n', AGENT);
    expect(rules).toEqual({ allow: [], disallow: [] });
    expect(isAllowed(rules, '/anything')).toBe(true);
  });

  it('considers only the first robotsMaxBytes bytes', () => {
    const text = `User-agent: *\n#${'x'.repeat(TRY.crawl.robotsMaxBytes)}\nDisallow: /late\n`;
    expect(parseRobots(text, AGENT).disallow).toEqual([]);
  });

  it('throws on an agent with no product token', () => {
    expect(() => parseRobots('', '*')).toThrow();
  });
});

describe('isAllowed', () => {
  it('lets the longest match win', () => {
    const rules = { allow: ['/shop/public'], disallow: ['/shop'] };
    expect(isAllowed(rules, '/shop/cart')).toBe(false);
    expect(isAllowed(rules, '/shop/public/item')).toBe(true);
    expect(isAllowed({ allow: ['/a'], disallow: ['/a/b'] }, '/a/b/c')).toBe(false);
  });

  it('lets allow win a tie', () => {
    expect(isAllowed({ allow: ['/page'], disallow: ['/page'] }, '/page')).toBe(true);
  });

  it('supports * and $', () => {
    const rules = { allow: [], disallow: ['/*.php$', '/private*/x'] };
    expect(isAllowed(rules, '/index.php')).toBe(false);
    expect(isAllowed(rules, '/index.php?a=1')).toBe(true);
    expect(isAllowed(rules, '/private-stuff/x')).toBe(false);
    expect(isAllowed(rules, '/privat/x')).toBe(true);
    expect(isAllowed({ allow: [], disallow: ['/$'] }, '/')).toBe(false);
    expect(isAllowed({ allow: [], disallow: ['/$'] }, '/a')).toBe(true);
  });

  it('matches the query and treats regex characters literally', () => {
    expect(isAllowed({ allow: [], disallow: ['/search?q='] }, '/search?q=x')).toBe(false);
    expect(isAllowed({ allow: [], disallow: ['/a.b'] }, '/axb')).toBe(true);
  });

  it('compares percent-encoding consistently', () => {
    expect(normalisePath('/%7euser/%2f/%c3%a9')).toBe('/~user/%2F/%C3%A9');
    expect(normalisePath('/é')).toBe('/%C3%A9');
    const rules = parseRobots('User-agent: *\nDisallow: /café\nDisallow: /%7Ejoe\n', AGENT);
    expect(isAllowed(rules, '/caf%c3%a9/menu')).toBe(false);
    expect(isAllowed(rules, '/~joe/')).toBe(false);
  });

  it('always allows /robots.txt', () => {
    expect(isAllowed({ allow: [], disallow: ['/'] }, '/robots.txt')).toBe(true);
    expect(isAllowed({ allow: [], disallow: ['/'] }, '/robots.txt.bak')).toBe(false);
  });

  it('throws on a path that does not start with /', () => {
    expect(() => isAllowed({ allow: [], disallow: [] }, 'nope')).toThrow();
  });
});

describe('robotsFromStatus', () => {
  it('parses 2xx', () => {
    expect(robotsFromStatus(200, 'User-agent: *\nDisallow: /x\n', AGENT).disallow).toEqual(['/x']);
  });

  it('allows everything on 4xx', () => {
    for (const s of [400, 401, 403, 404, 410]) expect(robotsFromStatus(s, null, AGENT), String(s)).toEqual({ allow: [], disallow: [] });
  });

  it('disallows everything on 5xx or no answer', () => {
    for (const [s, t] of [[500, 'x'], [503, null], [0, null], [200, null]] as const) {
      const rules = robotsFromStatus(s, t, AGENT);
      expect(isAllowed(rules, '/page'), String(s)).toBe(false);
    }
  });

  it('throws on an impossible status', () => {
    expect(() => robotsFromStatus(42, null, AGENT)).toThrow();
    expect(() => robotsFromStatus(600, null, AGENT)).toThrow();
  });
});
