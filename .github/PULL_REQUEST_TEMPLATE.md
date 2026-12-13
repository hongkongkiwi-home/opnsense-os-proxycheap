## Summary

<!-- What changed and why? Keep it concise. -->

## Type of Change

- [ ] Bug fix (`fix:`)
- [ ] New feature (`feat:`)
- [ ] Documentation (`docs:`)
- [ ] Tests (`test:`)
- [ ] Build / CI / chore (`chore:`)

## Verification

- [ ] `cd daemon && cargo test` passes
- [ ] `find src -name '*.php' -print0 | xargs -0 -n1 php -l` passes
- [ ] `php tests/php_unit_test.php` passes
- [ ] `python3 -m py_compile scripts/generate-lists.py` passes
- [ ] `sh -n scripts/*.sh src/opnsense/scripts/OPNsense/ProxyCheap/*.sh` passes
- [ ] Verified on OPNsense / FreeBSD (note version below, if applicable)
- [ ] No real API keys, secrets, JWTs, proxy passwords, or personal IPs included

## Screenshots (for UI changes)

<!-- Attach before/after screenshots if applicable. -->
