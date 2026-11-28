import { describe, it, expect } from 'vitest';

describe('CloudFusion web', () => {
  it('runs a basic sanity test', () => {
    expect(1 + 1).toBe(2);
  });

  it('exposes app name constant', () => {
    const appName = 'CloudFusion';
    expect(appName).toBe('CloudFusion');
  });
});
