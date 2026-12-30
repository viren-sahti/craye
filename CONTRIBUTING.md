<p align="center"><img src="assets/logo.png" alt="Craye logo" width="96"></p>


# Contributing

Contributions are welcome. Review, replies and merging are not promised.

1. Fork the project and create a branch.
2. Make one small, clear change.
3. Add a test if behavior changes.
4. Run these checks:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features --locked
```

5. Open a pull request.

By contributing, you agree that your work is licensed under the
[MIT license](LICENSE.md), and that you have the right to share it.
