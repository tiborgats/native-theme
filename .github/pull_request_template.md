## Summary

<!-- What changed and why? -->

## Related Issue

<!-- Link to the issue this PR addresses, if any: Fixes #123 -->

## Checklist

- [ ] CI is green on the branch's last commit and `./scripts/check_release.sh --beside-ci` passes on it (the canonical gate, CONTRIBUTING.md)
- [ ] `cargo fmt --all --check` passes
- [ ] `cargo clippy -p <crate> --all-targets` passes
- [ ] Tests pass (`cargo test -p <crate>`)
- [ ] Documentation updated (if applicable)
