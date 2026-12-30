<p align="center"><img src="assets/logo.png" alt="Craye logo" width="96"></p>

# Craye

A text editor for the terminal, written in Rust.

It has tabs, search and replace, syntax highlighting, themes and Lua plugins.

## Install

Needs a recent stable Rust and a C compiler.

```sh
cargo install --git https://github.com/viren-sahti/craye
```

Or clone the repository:

```sh
git clone https://github.com/viren-sahti/craye.git
cd craye
cargo install --path .
```

## Use

```sh
craye file.txt
```

Press `i` to type and `Esc` to stop.
`:w` saves, `:q` quits and `:help` lists everything else.

## License

[MIT](LICENSE.md). No warranty and no promised support.

[Contributing](CONTRIBUTING.md) ·
[Security](SECURITY.md) ·
[Support](SUPPORT.md) ·
[Code of conduct](CODE_OF_CONDUCT.md) ·
[Changelog](CHANGELOG.md)
