# Changing whattttttt

Start with [docs/DESIGN.md](docs/DESIGN.md); it is short and says which rules must hold.

## Building

[Rust](https://rustup.rs) and the Visual Studio C++ build tools are all that is needed.

```
cargo build -p whattttttt-shell --profile fast     builds in seconds, runs like the release
target\fast\whattttttt.exe --try                   beside your taskbar, no keys taken
```

Please use `--try` while working. If you do hide the taskbar and something goes wrong, `whattttttt --restore` brings it back.

## Before you send a change

```
cargo fmt --all
cargo clippy --workspace --all-targets
cargo test --workspace
```

- Logic belongs in `core`, with a test. A bug that can be tested gets a test that failed before the fix.
- A change to a view comes with a picture: `whattttttt --render home out.png`, dark and light, and once with `pl`, since Polish texts are longer.
- Nothing may run while nothing happens. After a change to timers or animations, look at the processor time of an idle copy.
- Anything near the taskbar must survive `taskkill /F` at any moment.
- `unsafe` stays in `platform`, `compose` and the few window files of `shell`, close to the call that needs it.
- Texts of the interface go through `tr("…")`. English is the key; Polish is in `crates/core/src/pl.txt`, one line each. Another language is
  one more such file.
- New dependencies need a reason. There are few on purpose.

## Releases

Every push to `main` makes a release, and so does running [the release workflow](.github/workflows/release.yml) by hand. It tests, builds and
publishes `whattttttt.exe`. The version is the major and minor number from `Cargo.toml` followed by the number of the run, so there is
nothing to edit or tag. Change the major or minor number in `Cargo.toml` to start a new series.

Running copies offer each new release, so try a change before it reaches `main`. To take a release back, delete it on GitHub and publish
a new one: nobody goes back to a lower number.

## Reporting a problem

Say which build of Windows you have (`winver`), how many screens and at what scaling, and whether it also happens with `--try`. If whattttttt ended by itself,
add `%LOCALAPPDATA%\whattttttt\crash.txt`.

## Licence

Contributions to `motion`, `shapes` and `compose` are under MIT or Apache-2.0, at the choice of whoever uses them; everything else is under GPL-3.0.
