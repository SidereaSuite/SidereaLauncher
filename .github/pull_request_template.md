## What and why

<!-- What does this change, and why? Link the issue if there is one. -->

## Checklist

- [ ] `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass
- [ ] `cd app && pnpm build && pnpm test` pass
- [ ] `cargo deny check` passes; new dependencies are GPL-compatible
- [ ] New or changed behaviour has a test that fails without the change
- [ ] Nothing is installed whose signature has not been verified; nothing touches a running app
- [ ] Commit messages follow `[TYPE] Message` (`[FEATURE]`, `[TASK]`, `[BUGFIX]`)
