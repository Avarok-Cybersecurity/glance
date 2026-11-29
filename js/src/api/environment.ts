// The run environment reported by every reporter (results-shape.md).
import { GLANCE_VERSION } from './meta.js';
import type { Environment } from './reporter-types.js';

export function environment(win: Window): Environment {
  const testEnvironment: Record<string, unknown> = {
    userAgent: win.navigator.userAgent,
    windowWidth: win.innerWidth,
    windowHeight: win.innerHeight,
  };
  const o = (win.screen as Screen | undefined)?.orientation;
  if (o !== undefined) {
    testEnvironment.orientationAngle = o.angle;
    testEnvironment.orientationType = o.type;
  }
  return {
    testEngine: { name: 'glance', version: GLANCE_VERSION },
    testRunner: { name: 'axe' },
    testEnvironment,
    timestamp: new Date().toISOString(),
    url: win.location.href,
  };
}
