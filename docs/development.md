<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 01:56:17.102591
+ Revised: 	2026/12/29 11:13:05.654156
-->

# Development guide

[README](../README.md) · [User guide](user-guide.md) · **Development guide** · [Design decisions](design-decisions.md)

For people who want to change the game. Start with the [design decisions](design-decisions.md) for how it is put together.

## Run it

You need [Rust](https://rustup.rs) 1.99 or newer.

```
git clone https://github.com/Ran-n/siltir.git    # or git@github.com:Ran-n/siltir.git
cd siltir
cargo run --release -p siltir
```

GitLab has the same: `https://gitlab.com/Ran-n/siltir.git` or `git@gitlab.com:Ran-n/siltir.git`.

Without `--release` it builds faster and runs slower. On Linux, install the
[packages Bevy needs](https://github.com/bevyengine/bevy/blob/latest/docs/linux_dependencies.md) first.

The game asks for a licence key after its trial, also when you build it yourself. The tests and `siltir-look` don't need one.

## Check it

```
bash scripts/ci.sh
```

It checks the formatting, lints, runs every test and looks for known faults in the libraries
(`cargo install cargo-audit --locked` first). The maintainer's computer runs it before every push; GitHub runs it on
other people's pull requests, and lints on Linux too.

## Look at it without playing

`siltir-look` plays scenes in a world that is never saved, opens no window and writes a picture of each scene:

```
cargo run --release -p siltir-look -- plan.json
```

```json
{
  "seed": 2026,
  "scenes": [
    { "file": "field.png", "hour": 9, "field": true, "tilt": -18, "from_behind": true },
    { "file": "menu.png", "paused": true, "language": "gl", "look": "cartoon" }
  ]
}
```

Without a `seed` the scenes are of the start screen.

`licence` in a scene shows what a licence server could have answered, for example `"licence": "invalid"` or `"licence": "trial"`.

Every setting of a scene is listed in `crates/tools/look/src/plan.rs`. The log also says how many frames a second each
scene reached, and how long the graphics card took for each part of a picture. With `"window": true` beside the `seed` it
plays in a real window; do that to measure speed or memory.

## Logs

The game writes `siltir.log` in its data folder and keeps the one before as `siltir-before.log`. Once a minute it says how
fast it runs and how much it holds. `RUST_LOG` chooses what is written, for example `RUST_LOG=siltir=debug`.

## Where worlds are kept

In the usual data folder of each system, under `Siltir`: `%APPDATA%\Siltir\data` on Windows. Each folder in
`worlds/` is one world, `pictures/` has what F2 saved and `settings.json` holds the settings. Copy the folder to back it up.
`SILTIR_DATA_DIR` names another folder for one run, which then has its licence in it too and has no trial.

## The licence

The game is licensed through [Clavren](https://github.com/Ran-n/clavren): `siltir-licence` names the server, the product
(`siltir`) and the public keys, and `siltir-ui-licence` asks and locks. Read Clavren's changelog before moving its tag in
`Cargo.toml`.

`Launch::licence` is what locks a game. The tests leave it out, or give it the licence server in memory from
`siltir_licence::test_support`. The real server is only asked by three tests, with the product's test key from Clavren's
Products page and nothing kept afterwards:

```
SILTIR_LICENCE_TEST_KEY=<key> cargo test -p siltir-licence live -- --ignored
SILTIR_LICENCE_TEST_KEY=<key> cargo test -p siltir --test it real_server -- --ignored
```

The trial is counted by Clavren's client while the game is open. A computer has one trial, for the copy that begins it: the
game run from source without `SILTIR_DATA_DIR` shares it with the installed one. The tests pass its time with
`siltir_licence::test_support::play`.

Never write a key into the repository. Without the product `siltir` on the server no key works, so run them before a
release that touches the licence.

## Rules that are easy to break

- The code that grows the land from a seed must keep giving the same land, or saved worlds break. Add new things with a
  new `seed.stream(…)` number and leave the old ones alone.
- The save format has a number. Old formats must keep opening; `crates/model/save/tests/it/golden/` holds one of each.
- Whatever is drawn on the land comes from the world crate, so that players can take it. Don't scatter anything in the
  drawing code.
- Everything drawn needs a realistic and a cartoon version; `Look::choose` picks between two values.
- Every text goes in `siltir-language`, in all languages at once.

## Backlog

Planned work is in [TODO.md](../TODO.md), one self-contained item each.

## Trying the updater

A copy built from source never looks for updates. A debug build does when these variables are set; a release build ignores
them:

| Variable | What it does |
| --- | --- |
| `SILTIR_RELEASE_TARGET` | Acts as a release build for a target, such as `windows-x86_64` |
| `SILTIR_UPDATE_SOURCES` | Asks two other addresses, `<github>\|<gitlab>`, over plain HTTP too |
| `SILTIR_UPDATE_KEY` | Trusts this public key instead of the built-in ones |
| `SILTIR_UPDATE_DIR` | Downloads into this folder |
| `SILTIR_UPDATE_REPLACE` | Puts the update in place of this file instead of the program |

`crates/tools/test-forge` is the small server the tests ask.

## Releases

A release is built by CI from a pushed tag and published by the maintainer's machine after signing. Each release
has exactly these files for Windows, the only target:

| Runner | Target | Files, for version `X.Y.Z` |
|---|---|---|
| `windows-2022` | `windows-x86_64` | `siltir-X.Y.Z-windows-x86_64-portable.exe` (one file, runs from anywhere), `siltir-X.Y.Z-windows-x86_64-setup.exe` (the installer), and for each of them a `.b3` checksum and a `.minisig` signature: six files |

The release workflow makes the first four (the two exes and their `.b3`); the `.minisig` files are added by the
maintainer. The name of each file comes from `siltir-asset-name`, which the workflow and the app both call.

**Steps:**

1. Choose the new version's level from the diff. Set `version` under `[workspace.package]` in `Cargo.toml`. The
   first published release is 0.1.1: 0.1.0 was tagged, but its build failed and nobody got it.
2. In `CHANGELOG.md`, rename `## [Unreleased]` to `## [X.Y.Z] - YYYY-MM-DD` (the release workflow fails when
   that heading is missing) and start a new `## [Unreleased]` above it.
3. On the commit to release, run `bash scripts/ci.sh`, build the installer and test it (below), and play the installed
   game. Stop on any failure.
4. Commit, then create the tag on that commit and push the branch and the tag to both forges:
   `git tag vX.Y.Z` and `git push <remote> main vX.Y.Z` for `github` and `gitlab`. The tag must be the
   checked-out commit, or the signing script refuses.
5. The `release` workflow (`.github/workflows/release.yml`) checks that the tag matches `Cargo.toml` and that the
   changelog has a section for it, builds the portable exe and the installer for
   `windows-x86_64` with `SILTIR_RELEASE_TARGET` set, tests the installer, writes the `.b3` files, attests the build
   and creates a **draft** GitHub release with the changelog section as its notes.
6. From the tag's checkout on the maintainer's machine, run `.\scripts\release.ps1`. It downloads the draft's files,
   checks each `.b3`, checks each exe's build attestation (`gh attestation verify`), signs the two exes with the
   release key, verifies the signatures, uploads the two `.minisig` files to the draft, creates the GitLab
   release with all six files, publishes the GitHub draft, and checks that every forge lists every file at
   its size. `-DryRun` runs the read-only steps and prints the rest. A file that fails a check is never signed.

**The installer, built and tested by hand** (the release workflow does the same):

```bat
cargo build --release --locked -p siltir
.\packaging\windows\build-installer.ps1
.\packaging\windows\test-installer.ps1
```

`build-installer.ps1` reads the version from `Cargo.toml`, needs Inno Setup 6, and prints the path of the setup it made.
`test-installer.ps1` installs, updates and uninstalls in a scratch folder. It refuses to run while Siltir is installed on
the computer; leave the installed copy alone, since the release workflow runs the same test before it makes the draft.

With `SILTIR_NO_DRAWING` set to anything, the game opens an empty window and draws nothing. The release workflow sets it
for the installer test ([why](design-decisions.md#the-installer-is-tested-without-drawing)). If the build job still ends
with "lost communication with the server", run it again: `gh run rerun <run> --failed`.

**Requirements for step 6:** `gpg` holding the maintainer's key with no passphrase prompt, the encrypted signing key
(see [Signing keys](#signing-keys)), `gh` and `glab` signed in, `b3sum` 1.8.7 and Git Bash.

The repository the script names is `Ran-n/siltir` on GitHub and GitLab; both must exist and be public.

**Testing a release file by hand** (any user, or the maintainer after a release): `b3sum --check <file>.b3`, then
`minisign -Vm <file> -P <key>` with one of the two keys printed in the README.

## Signing keys

Each release is signed with the release signing key, a random Ed25519 key generated by `siltir-sign` and kept in
minisign's format. There are two keys: the signing key, which signs every release, and a backup key, which signs
only a rotation release. Both public keys are built into the app (`crates/model/update/src/signature/keys.rs`,
`RELEASE_KEYS`, signing key first) and are published in the README. The `siltir-sign keys` command prints them in
minisign's form; a test checks that the README lists them.

| Key | Where it lives | Who uses it |
|---|---|---|
| Signing key | `~/.release-keys/siltir-release-signing.key.gpg`, encrypted to the maintainer's GPG key (the fingerprint on the `GPG` line of `CONTRIBUTORS`), plus a copy in the maintainer's password manager | the release script, unattended |
| Backup key | only the maintainer's password manager; no file on any computer | used for a key rotation only |

**Signing a release** (the release script does this; by hand, from Git Bash):

```bash
gpg --batch -q --pinentry-mode error -d ~/.release-keys/siltir-release-signing.key.gpg \
  | target/release/siltir-sign sign - siltir-X.Y.Z-windows-x86_64-portable.exe siltir-X.Y.Z-windows-x86_64-setup.exe
target/release/siltir-sign verify siltir-X.Y.Z-windows-x86_64-portable.exe siltir-X.Y.Z-windows-x86_64-setup.exe
```

The key is decrypted straight into the signing tool through the pipe and is never written to a file. With a
password manager instead of GPG, the same pipe starts with `keepassxc-cli show -s -a Password <database> "<entry>"`.
`siltir-sign` reads a key from a pasted prompt or from standard input, trims the whitespace around it, signs only
files named for the checkout's version, and never overwrites an existing `.minisig`.

**Making the keys** (once, or for a rotation):

1. `target/release/siltir-sign keygen <file>` writes a new key in a new file; it never overwrites one. Make one for
   the signing key and one for the backup. Put the two public keys (hex) into `RELEASE_KEYS`, signing key first.
2. Publish both public keys in minisign's form in the README, and run `cargo test -p siltir-sign` (the test that
   compares them with the README).
3. Save both secret files in the password manager. Delete nothing until both are saved.
4. Check that each file still gives its public key: `siltir-sign public <file>`, against `RELEASE_KEYS`.
5. Encrypt the signing key to the maintainer's GPG key:
   `gpg --batch -e -r <fingerprint> -o <file>.gpg <file>`. Check that `gpg --batch -q -d <file>.gpg` gives back the
   same bytes (compare BLAKE3 hashes, never print the key). Then remove the plain signing file.
6. Remove the plain backup file the same way.

**Removing a plain key file:** overwrite it, then remove it, with `shred -u -z -n 3 <file>` in Git Bash, and check
it is gone. Never use `rm`, `del` or the Recycle Bin for one.

**Rotation:** the backup key is handed over for the rotation only, piped or pasted, and never written to the repository.
The rotation release is signed with it, then the copy is removed. The new key pair follows the steps above.

**Rules:** the signing key never goes to CI, a forge or the repository. Its folder, `~/.release-keys/`, holds nothing
else. If the GPG key changes, re-encrypt every `.gpg` file to the new fingerprint before the old key goes, and check
each. A GPG key without a passphrase is what lets the release run unattended; if it ever gains a passphrase, or is
missing, the release stops and the maintainer is asked, rather than falling back to a plain key file.

## Third-party licences

`THIRD-PARTY-LICENSES.txt` holds the licence of every library in the game. `cargo test -p siltir-about` fails when one is
missing. Write the file again with [cargo-about](https://github.com/EmbarkStudios/cargo-about):

```
cargo about generate -c packaging/licences/about.toml packaging/licences/third-party.hbs -o THIRD-PARTY-LICENSES.txt
```

## The icon

`python packaging/icon/render.py` makes the icon files from `assets/brand/siltir.svg`. It needs Pillow and Inkscape.
