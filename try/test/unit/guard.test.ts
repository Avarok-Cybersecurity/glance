import { describe, expect, it } from 'vitest';
import { TRY } from '../../src/core/config.js';
import { checkUrl, checkUrlShape, resolveRedirect, type Resolver, type Verdict } from '../../src/core/guard.js';

const fakeResolver = (answers: Record<string, readonly string[]>): Resolver & { asked: string[] } => {
  const asked: string[] = [];
  return {
    asked,
    resolve: async (host: string) => {
      asked.push(host);
      const a = answers[host];
      if (a === undefined) throw new Error(`NXDOMAIN ${host}`);
      return a;
    },
  };
};
const reasonOf = (v: Verdict): string => (v.ok ? 'ok' : v.reason);

describe('checkUrlShape', () => {
  it('refuses private IP literals in every host form', () => {
    for (const u of ['http://169.254.169.254/latest/meta-data/', 'http://127.0.0.1/', 'http://10.1.2.3/', 'http://172.16.0.1/', 'http://172.31.255.255/', 'http://192.168.1.1/', 'http://100.64.0.1/', 'http://0.0.0.0/', 'http://[::1]/', 'http://[fe80::1]/', 'http://[fc00::1]/', 'http://[fd00:ec2::254]/', 'http://[::ffff:127.0.0.1]/', 'http://[::ffff:7f00:1]/', 'http://2130706433/', 'http://0x7f000001/', 'http://0177.0.0.1/', 'http://127.1/']) {
      expect(checkUrlShape(u).ok, u).toBe(false);
    }
    expect(reasonOf(checkUrlShape('http://2130706433/'))).toBe('the address is a loopback address');
    expect(reasonOf(checkUrlShape('http://100.64.0.1/'))).toBe('the address is a shared address space (CGNAT)');
  });

  it('accepts public IP literals', () => {
    expect(checkUrlShape('http://172.32.0.1/').ok).toBe(true);
    expect(checkUrlShape('http://100.128.0.1/').ok).toBe(true);
    expect(checkUrlShape('https://[2606:4700:4700::1111]/').ok).toBe(true);
  });

  it('refuses internal host names', () => {
    for (const u of ['http://localhost/', 'http://LOCALHOST./', 'http://app.localhost/', 'http://metadata.google.internal/', 'http://db.corp.internal/', 'http://printer.local/', 'http://box.localdomain/', 'http://nas.home.arpa/', 'http://abc.onion/', 'http://intranet/']) {
      expect(checkUrlShape(u).ok, u).toBe(false);
    }
    expect(reasonOf(checkUrlShape('http://intranet/'))).toMatch(/single-label/);
  });

  it('refuses other schemes', () => {
    for (const u of ['ftp://example.com/', 'file:///etc/passwd', 'javascript:alert(1)', 'data:text/html,hi']) {
      expect(reasonOf(checkUrlShape(u)), u).toBe('only http and https addresses are scanned');
    }
  });

  it('accepts only default ports', () => {
    expect(reasonOf(checkUrlShape('http://example.com:8080/'))).toMatch(/only the default ports/);
    expect(reasonOf(checkUrlShape('https://example.com:22/'))).toMatch(/only the default ports/);
    expect(reasonOf(checkUrlShape('http://example.com:443/'))).toMatch(/only the default ports/);
    const v = checkUrlShape('https://example.com:443/');
    expect(v.ok && v.url.port).toBe('');
    expect(checkUrlShape('http://example.com:80/').ok).toBe(true);
  });

  it('refuses credentials, relative and over-long addresses', () => {
    expect(reasonOf(checkUrlShape('https://user:pass@example.com/'))).toMatch(/user name or password/);
    expect(reasonOf(checkUrlShape('https://user@example.com/'))).toMatch(/user name or password/);
    expect(reasonOf(checkUrlShape('/relative'))).toBe('not a valid absolute address');
    const long = `https://example.com/${'a'.repeat(TRY.fetch.maxUrlLength)}`;
    expect(reasonOf(checkUrlShape(long))).toMatch(/longer than/);
  });

  it('accepts an ordinary public address', () => {
    const v = checkUrlShape('https://example.com/path?q=1');
    expect(v.ok && v.url.href).toBe('https://example.com/path?q=1');
  });
});

describe('checkUrl', () => {
  it('accepts a host whose every answer is public', async () => {
    const r = fakeResolver({ 'example.com': ['93.184.215.14', '2606:2800:21f:cb07:6820:80da:af6b:8b2c'] });
    expect((await checkUrl('https://example.com/', r)).ok).toBe(true);
    expect(r.asked).toEqual(['example.com']);
  });

  it('refuses a host resolving to a private address', async () => {
    const r = fakeResolver({ 'evil.example': ['10.0.0.5'] });
    expect(reasonOf(await checkUrl('https://evil.example/', r))).toBe('evil.example resolves to a private network address');
  });

  it('refuses when any one answer is not public', async () => {
    const r = fakeResolver({ 'mixed.example': ['93.184.215.14', '169.254.169.254'] });
    expect(reasonOf(await checkUrl('https://mixed.example/', r))).toMatch(/resolves to a link-local address/);
    const v6 = fakeResolver({ 'mixed6.example': ['93.184.215.14', '::1'] });
    expect(reasonOf(await checkUrl('https://mixed6.example/', v6))).toMatch(/resolves to a loopback address/);
  });

  it('refuses when resolution fails, is empty or returns junk', async () => {
    expect(reasonOf(await checkUrl('https://nx.example/', fakeResolver({})))).toBe('could not resolve nx.example');
    expect(reasonOf(await checkUrl('https://empty.example/', fakeResolver({ 'empty.example': [] })))).toMatch(/no addresses/);
    expect(reasonOf(await checkUrl('https://junk.example/', fakeResolver({ 'junk.example': ['not-an-ip'] })))).toMatch(/not an IP address/);
  });

  it('does not resolve a public IP literal and stops before DNS on a bad shape', async () => {
    const r = fakeResolver({});
    expect((await checkUrl('http://8.8.8.8/', r)).ok).toBe(true);
    expect((await checkUrl('http://localhost/', r)).ok).toBe(false);
    expect(r.asked).toEqual([]);
  });
});

describe('resolveRedirect', () => {
  const from = new URL('https://example.com/a/b');

  it('refuses a redirect to a private literal', () => {
    expect(reasonOf(resolveRedirect(from, 'http://127.0.0.1/admin', 1))).toBe('the address is a loopback address');
    expect(resolveRedirect(from, 'http://[::ffff:169.254.169.254]/', 1).ok).toBe(false);
  });

  it('caps the number of hops', () => {
    expect(resolveRedirect(from, '/next', TRY.fetch.maxRedirects).ok).toBe(true);
    expect(reasonOf(resolveRedirect(from, '/next', TRY.fetch.maxRedirects + 1))).toBe('too many redirects');
    expect(() => resolveRedirect(from, '/next', 0)).toThrow();
  });

  it('resolves a relative Location against the current address', () => {
    const v = resolveRedirect(from, '../c?x=1', 1);
    expect(v.ok && v.url.href).toBe('https://example.com/c?x=1');
  });

  it('refuses a missing Location', () => {
    expect(reasonOf(resolveRedirect(from, null, 1))).toMatch(/without a Location/);
    expect(reasonOf(resolveRedirect(from, '', 1))).toMatch(/without a Location/);
  });

  it('refuses a redirect to another scheme or port', () => {
    expect(resolveRedirect(from, 'file:///etc/passwd', 1).ok).toBe(false);
    expect(resolveRedirect(from, 'https://example.com:8443/', 1).ok).toBe(false);
  });
});
