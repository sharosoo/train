# Web Deployment Deferred Backlog

This rewrite targets desktop-first delivery only.

## Decision

- Web deployment is explicitly deferred and is out of scope for Task 10.
- No web hosting, server packaging, or browser production deployment is implemented in this repository.

## Follow-up Backlog

1. Define web-specific threat model and auth/session boundaries.
2. Split desktop-only command assumptions from browser-safe API boundaries.
3. Add deployment topology options (static frontend + API, SSR, or edge workers).
4. Introduce web CI/CD environments and release promotion policy.
5. Re-evaluate provider protocol constraints for browser runtime support.
