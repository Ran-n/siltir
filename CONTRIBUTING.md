Thank you for your interest in contributing.

---

## Table of Contents

- [Code of Conduct](#code-of-conduct)
- [Reporting Bugs](#reporting-bugs)
- [Suggesting Features](#suggesting-features)
- [Submitting Changes](#submitting-changes)
- [Code Style](#code-style)
- [Commit Style](#commit-style)
- [License](#license)

---

## Code of Conduct

Treat everyone with respect. Harassment, discrimination, personal attacks, and bad-faith participation are not acceptable.
Discuss ideas and technical decisions constructively, and respect people's privacy.
For conduct concerns or reports unsuitable for public discussion, contact the maintainer using the Founder's Email field
in [CONTRIBUTORS](CONTRIBUTORS).

---

## Reporting Bugs

Open an issue containing:

- A clear, specific title
- Steps to reproduce the problem, and the seed of the world if it is about the land
- Expected behavior and actual behavior
- Your operating system, the version of the game and your graphics card

Search existing reports first.

---

## Suggesting Features

Open an issue that describes the problem, your proposed solution, and the alternatives you considered.

---

## Submitting Changes

1. Fork the repository and clone your fork.
2. Create a focused branch from `main`.
3. Make the change, add tests, and update the relevant documentation.
4. Update the changelog when preparing the commit, then commit using the style below.
5. Open a pull request against `main`.
6. Describe why the change is needed and how you verified it.

Run the tests with `cargo test --workspace`. If you change how anything on the screen looks, take pictures with
`siltir-look` (see the [development guide](docs/development.md)) and add them to the pull request.

Keep each pull request focused on one concern.
Do not include credentials, private configuration, or unrelated generated files.

---

## Code Style

Run `cargo fmt --all` and `cargo clippy --workspace --all-targets -- -D warnings` before a pull request;
both must pass with no warning. The limits Clippy enforces are listed in `clippy.toml`:

- A function has at most 40 code lines, at most 4 parameters, and no `bool` parameters.
- Nesting is at most 4 levels deep inside a function.
- A module with children is `foo.rs` beside a `foo/` folder, never `foo/mod.rs`.

When a limit truly doesn't fit, write the exception beside the code with its reason:
`#[expect(clippy::too_many_lines, reason = "...")]`. `#[allow]` is refused.

---

## Commit Style

Use a bracketed prefix in the title and a Conventional Commits body.

| Title prefix | Conventional Commits type | Purpose |
| --- | --- | --- |
| `[A]` | `feat` | Add a feature |
| `[R]` | `refactor` | Restructure existing code |
| `[F]` | `fix` | Fix a defect |
| `[D]` | `docs` | Change documentation |
| `[T]` | `test` | Add or change tests |
| `[C]` | `chore` | Maintain repository tooling or configuration |
| `[P]` | `perf` | Improve performance |
| `[B]` | `build` | Change builds or dependencies |
| `[S]` | `style` | Change formatting or code style |

Rules:

- Use the bracketed prefix in the title; do not replace it with a Conventional Commits prefix.
- Use a lowercase imperative verb in the Conventional Commits body; scope is optional.
- Identify breaking changes with `feat!` / `fix!` in the body or a `BREAKING CHANGE:` footer.
- Never add a `Co-Authored-By` line.
- Update [CHANGELOG.md](CHANGELOG.md) in the same commit.

Example:

```text
[A] Add barley

feat(farming): add a crop that likes the cold
```

---

## License

Contributions are governed by the [PayBack License (PBL) v2.1](LICENSE).
Personal and non-commercial use is free; commercial use is subject to its revenue-sharing terms.

Contributing does not transfer your copyright. Non-trivial contributions may entitle you to revenue sharing,
subject to listing in [CONTRIBUTORS](CONTRIBUTORS) and the license's quorum-vote process.
