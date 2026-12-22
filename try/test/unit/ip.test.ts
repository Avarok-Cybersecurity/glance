import { describe, expect, it } from 'vitest';
import { classifyIp, endsInNumber, parseIp, type Ip } from '../../src/core/ip.js';

const ip = (host: string): Ip => {
  const parsed = parseIp(host);
  if (parsed === undefined) throw new Error(`test setup: ${host} did not parse`);
  return parsed;
};
const isPublic = (host: string): boolean => classifyIp(ip(host)).public;
const reason = (host: string): string => {
  const c = classifyIp(ip(host));
  return c.public ? 'public' : c.reason;
};

describe('parseIp', () => {
  it('parses dotted and WHATWG number forms of IPv4 to the same bytes', () => {
    for (const form of ['127.0.0.1', '2130706433', '0x7f000001', '017700000001', '127.1', '0x7f.1', '0177.0.0.1', '127.0.0.1.']) {
      expect(parseIp(form), form).toEqual({ v: 4, bytes: [127, 0, 0, 1] });
    }
  });

  it('returns undefined for out-of-range or malformed IPv4', () => {
    for (const bad of ['256.0.0.1', '1.2.3.4.5', '0x100000000', '4294967296', '08.0.0.1', '1.2.3.0xg', 'example.com', '1..2']) {
      expect(parseIp(bad), bad).toBeUndefined();
    }
    expect(parseIp('0x')).toEqual({ v: 4, bytes: [0, 0, 0, 0] });
    expect(parseIp('1.2.3.0x')).toEqual({ v: 4, bytes: [1, 2, 3, 0] });
  });

  it('parses IPv6 with and without brackets, compression and an IPv4 tail', () => {
    expect(parseIp('[::1]')).toEqual({ v: 6, words: [0, 0, 0, 0, 0, 0, 0, 1] });
    expect(parseIp('::ffff:127.0.0.1')).toEqual(parseIp('::ffff:7f00:1'));
    expect(parseIp('fd00:ec2::254')).toEqual({ v: 6, words: [0xfd00, 0xec2, 0, 0, 0, 0, 0, 0x254] });
    expect(parseIp('1:2:3:4:5:6:7:8')).toEqual({ v: 6, words: [1, 2, 3, 4, 5, 6, 7, 8] });
  });

  it('refuses zone ids and malformed IPv6', () => {
    for (const bad of ['fe80::1%eth0', '[fe80::1%25eth0]', '1::2::3', '1:2:3:4:5:6:7:8:9', '1:2:3', '::12345', '::1.2.3.256', '::01.2.3.4']) {
      expect(parseIp(bad), bad).toBeUndefined();
    }
  });

  it('endsInNumber flags hosts the URL parser treats as IPv4', () => {
    expect(endsInNumber('1.2.3.4.5')).toBe(true);
    expect(endsInNumber('foo.0x1')).toBe(true);
    expect(endsInNumber('example.com')).toBe(false);
  });
});

describe('classifyIp IPv4', () => {
  it('refuses the non-public ranges', () => {
    expect(reason('169.254.169.254')).toBe('link-local address (includes cloud metadata)');
    expect(reason('127.0.0.1')).toBe('loopback address');
    expect(reason('10.1.2.3')).toBe('private network address');
    expect(reason('192.168.1.1')).toBe('private network address');
    expect(reason('100.64.0.1')).toBe('shared address space (CGNAT)');
    expect(reason('100.127.255.255')).toBe('shared address space (CGNAT)');
    for (const h of ['0.0.0.0', '172.16.0.1', '172.31.255.255', '192.0.0.8', '192.0.2.1', '198.18.0.1', '198.19.255.255', '198.51.100.1', '203.0.113.1', '224.0.0.1', '239.255.255.255', '240.0.0.1', '255.255.255.255']) {
      expect(isPublic(h), h).toBe(false);
    }
  });

  it('accepts addresses just outside the ranges', () => {
    for (const h of ['172.32.0.1', '172.15.255.255', '100.128.0.1', '100.63.255.255', '198.20.0.1', '192.0.3.1', '8.8.8.8', '1.1.1.1', '223.255.255.255']) {
      expect(isPublic(h), h).toBe(true);
    }
  });
});

describe('classifyIp IPv6', () => {
  it('refuses the non-public ranges', () => {
    expect(reason('::')).toBe('unspecified address');
    expect(reason('::1')).toBe('loopback address');
    expect(reason('fe80::1')).toBe('link-local address');
    expect(reason('fec0::1')).toBe('site-local address');
    expect(reason('fc00::1')).toBe('unique local address (includes cloud metadata)');
    expect(reason('fd00:ec2::254')).toBe('unique local address (includes cloud metadata)');
    expect(reason('ff02::1')).toBe('multicast address');
    expect(reason('2001:db8::1')).toBe('documentation address');
    expect(reason('100::1')).toBe('discard-only address');
  });

  it('classifies embedded IPv4 by the IPv4 address', () => {
    expect(reason('::ffff:127.0.0.1')).toBe('loopback address');
    expect(reason('::ffff:7f00:1')).toBe('loopback address');
    expect(reason('::ffff:a9fe:a9fe')).toBe('link-local address (includes cloud metadata)');
    expect(reason('::10.0.0.1')).toBe('private network address');
    expect(reason('64:ff9b::7f00:1')).toBe('loopback address');
    expect(reason('2002:7f00:1::')).toBe('loopback address');
    expect(isPublic('::ffff:8.8.8.8')).toBe(true);
    expect(isPublic('64:ff9b::808:808')).toBe(true);
    expect(isPublic('2002:808:808::1')).toBe(true);
  });

  it('accepts global unicast', () => {
    expect(isPublic('2606:4700:4700::1111')).toBe(true);
    expect(isPublic('2001:db9::1')).toBe(true);
  });

  it('throws on a malformed Ip value', () => {
    expect(() => classifyIp({ v: 6, words: [1, 2] })).toThrow(/8 words/);
  });
});
