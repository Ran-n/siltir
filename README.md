<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 01:56:17.131968
+ Revised: 	2026/12/28 19:51:02.966556
-->

<div align="center">

# Siltir

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/brand/siltir-title-dark.svg">
  <img src="assets/brand/siltir-title-light.svg" width="420" alt="Siltir">
</picture>

### An endless land to explore, reshape and put to work

A sandbox with smooth land that goes on for ever. Discover it, dig it, build on it, and find out how to make it work for
you.

<a href="https://github.com/Ran-n/siltir/releases/latest"><img src="assets/badges/download.svg" alt="Download for Windows"></a>

<a href="https://github.com/Ran-n/siltir/releases"><img src="assets/badges/github-releases.svg" alt="GitHub releases"></a>
<a href="https://gitlab.com/Ran-n/siltir/-/releases"><img src="assets/badges/gitlab-releases.svg" alt="GitLab releases"></a>

<a href="https://github.com/Ran-n/siltir/releases/latest"><img src="https://img.shields.io/github/v/release/Ran-n/siltir?label=version&color=44682e" alt="Latest version"></a>
<a href="LICENSE"><img src="assets/badges/license.svg" alt="License: PayBack License v2.1"></a>

<img src="assets/screenshots/field.png" width="900" alt="A person in a straw hat beside a field of wheat, cabbages and pumpkins, with trees and mountains behind">

[Why Siltir?](#why-siltir) · [A first day](#a-first-day) · [Download](#download-and-install) · [Your data](#privacy-and-your-data) · [Questions](#questions) · [Run from source](#run-from-source)

</div>

> [!NOTE]
> Siltir is at its very beginning and its name is provisional. It has only been run on Windows. Electronics and machines
> for farms that run by themselves, crafting, cooking, animals, villages,
> enemies and playing together are planned, not built.

---

## Why Siltir?

- **Land without blocks.** Hills, rivers, cliffs and caves are smooth, and you can dig, heap up and level all of it.
- **Every spadeful counts.** What you dig out is exactly what you can put back.
- **Nothing is only scenery.** Pick any flower or mushroom, cut the tall grass, fell the trees, break the rocks.
- **Things move by themselves.** What you let go of rolls downhill, floats down rivers and falls into hoppers that fill
  your chests. What to make of that is up to you.
- **Two looks.** Realistic or cartoon: switch whenever you like, the world stays the same.
- **Crops with parents.** Ripe neighbours cross. Keep the best seeds and breed for bigger harvests, faster growth,
  hardiness or colour.
- **Warm and cold places.** Pumpkins like it hot and cabbages don't. Hardy plants let you farm further up the mountain.
- **An endless world from one number.** The same seed always grows the same land. Keep as many worlds as you like.
- **Through your eyes, over your shoulder or face to face.** One key switches the view.

<div align="center">
<img src="assets/screenshots/cartoon.png" width="700" alt="The same field in the cartoon look: rounder trees, brighter colours and a bigger hat">

*The same place in the cartoon look*
</div>

---

## A first day

1. You create a world, with a seed of your own or a surprise, and wake in a mild meadow near water with a handful of
   wild seeds.
2. Take the rake and level a patch of ground. The earth you scrape off goes into your bag.
3. Turn it with the hoe, sow wheat in rows and water it.
4. While it grows, dig into the hillside. Copper and iron lie deeper down. Or
   take the axe to the woods and gather flowers on the way.
5. Harvest the ripe wheat with the left button. Ears that grew side by side give crossed seeds.
6. Sow again. The game always sows your most promising seed first.
7. Fell a few trees, open the bag with E and pick a piece. Build walls, a roof and a door, and a chest for what you
   gathered. Taking a piece down gives back all it cost.

| Key | What it does |
| --- | --- |
| W A S D, Space | Walk, jump |
| Ctrl, or W twice | Run |
| Shift | Crouch: slow, low, and never off an edge |
| Left button | Dig, break, pick, harvest |
| Right button | Use what you hold: put it down, level, till, water, sow |
| Middle button | Take what goes with the thing you look at |
| 1 to 9, mouse wheel | Choose one of the nine things on your belt |
| Right button on a door, chest or hopper | Open it. Crouch to build against it instead |
| Q, Ctrl and Q | Throw one of what you hold, or all of it. Walk over things on the ground to pick them up |
| E | Open or close the bag, to choose what goes on the belt |
| F1, F2, F5, F11 | Hide the texts, save a picture, change the view, full screen |
| Esc | Pause: look, field of view, language, about and updates, save and leave |

The [user guide](docs/user-guide.md) has the rest.

---

## Download and install

Get it from the [latest release](https://github.com/Ran-n/siltir/releases/latest), or from
[GitLab](https://gitlab.com/Ran-n/siltir/-/releases).

| File | What it is |
| --- | --- |
| **`siltir-X.Y.Z-windows-x86_64-setup.exe`** | **The installer. Pick this one on Windows.** It installs the game for everyone on the computer, so Windows asks for administrator permission; "only for me" can be chosen too. |
| `siltir-X.Y.Z-windows-x86_64-portable.exe` | The portable version: one file that runs from wherever you put it and installs nothing. |

Siltir can be tried without a key: the **trial** begins by itself the first time the game opens with internet, and counts
only the time the game is open. After it, or at any time before, enter a **licence key**. **How to get a key** on that
screen opens the page that says how. One key is for one computer.

Siltir updates itself: it looks for a new version when it starts and installs it when you say so. Your worlds and
settings stay when you update, and when you uninstall.

> [!NOTE]
> **Windows:** Siltir isn't code-signed for Windows, so SmartScreen may warn that the publisher is unknown the first time
> you run a download. Choose **More info**, then **Run anyway**.

<details>
<summary><b>Check that a download is genuine</b></summary>

Every file has a checksum (`.b3`) and a signature (`.minisig`) beside it. In a terminal, in the folder with the files:

```
b3sum --check siltir-X.Y.Z-windows-x86_64-setup.exe.b3
```

Check the signature with [minisign](https://jedisct1.github.io/minisign/) and either of the two release keys. The first
signs every release and the second is a backup:

```
minisign -Vm siltir-X.Y.Z-windows-x86_64-setup.exe -P RWRbZweS9KaKdmLmwIjd4IL3Q3y868ec5LJ7efiARPbIiPEaanqP2AQv
minisign -Vm siltir-X.Y.Z-windows-x86_64-setup.exe -P RWSbVVazIe9AeKz//9PlFfKEx4e3pE0wzdZKHFvcBlWIZEBwJPXVwSIs
```

With the GitHub CLI you can also check that GitHub built it from this repository:

```
gh attestation verify siltir-X.Y.Z-windows-x86_64-setup.exe --repo Ran-n/siltir
```

</details>

---

## Privacy and your data

- **No account, no name.** The game goes online for two things only: its licence or trial, and new versions.
- **The licence.** Activating sends your key, this computer's name and the game's version to `clavren.breren.com`. After
  that a signed check goes there once a day while you play. The saved licence is encrypted for your Windows account, and a
  copy of it is useless elsewhere.
- **The trial.** Without a key, the game sends how long it was used, a random code for this copy and a code for the
  computer to the same place: when it opens the first time, every 15 minutes of use, and once a day after the trial. The
  computer's code is made from Windows' own ID and can't be turned back into it. No name or email is sent.
- **New versions.** The game looks for them on GitHub and GitLab and tells them nothing but its own version.
  **About Siltir › Check automatically** turns it off. Like every site, all of them see your address on the internet.
- **Your worlds stay on your computer.** They are saved when you pause, when you leave and every two minutes. The
  [user guide](docs/user-guide.md#your-files) says where.

---

## Questions

<details><summary><b>Is it free?</b></summary>

Every copy needs a licence key after its trial. Under the [PayBack License](LICENSE), personal and other non-commercial use is free and
commercial use shares its revenue.
</details>

<details><summary><b>Do I need an account?</b></summary>

No, only a licence key once the trial is over.
</details>

<details><summary><b>Can I play without internet?</b></summary>

Yes, for up to 30 days at a time. Activating the key needs internet, and after that every check starts the 30 days again.
The trial needs internet only to begin.
</details>

<details><summary><b>Can I use one key on two computers?</b></summary>

No: one key, one computer. To move it, write to ran.hash@proton.me and ask for it to be freed.
</details>

<details><summary><b>Which computers does it run on?</b></summary>

So far it has been tried on one Windows PC with a GeForce RTX 2060. Other systems come later.
</details>

<details><summary><b>How do I update it?</b></summary>

When there is a new version, the start screen and the pause menu say so. Choose **Update and restart**. Your world is
saved first.
</details>

<details><summary><b>Windows warns me about it. What now?</b></summary>

Choose **More info**, then **Run anyway**. The user guide has more under
[Troubleshooting](docs/user-guide.md#troubleshooting).
</details>

<details><summary><b>What does the name mean?</b></summary>

It joins two old Celtic words, for "seed" and "dry land". It may still change.
</details>

<details><summary><b>How do I report a problem?</b></summary>

See [Reporting Bugs](CONTRIBUTING.md#reporting-bugs).
</details>

---

## Run from source

With [Rust](https://rustup.rs) installed, in this folder:

```
cargo run --release -p siltir
```

The first build takes a while. A copy you build asks for a licence key like any other. The [development guide](docs/development.md) has the rest.

---

## Contributing

Contributions are welcome; [CONTRIBUTING.md](CONTRIBUTING.md) explains how. Contributors are recorded in
[CONTRIBUTORS](CONTRIBUTORS), which is also the license's record of revenue shares.

---

## Technical details

| Document | What's in it |
| --- | --- |
| [User guide](docs/user-guide.md) | Every key and rule, updates, troubleshooting |
| [Development guide](docs/development.md) | Building, checking, taking pictures, where files are kept |
| [Design decisions](docs/design-decisions.md) | Why it is built the way it is |
| [Changelog](CHANGELOG.md) | What changed |

**Built with** Rust and [Bevy](https://bevy.org).

**Credits:** the badges come from [shields.io](https://shields.io) with logos by [Simple Icons](https://simpleicons.org). Fira Sans by The Mozilla Foundation and Telefonica S.A., under the
[SIL Open Font License 1.1](assets/fonts/FiraSans-LICENSE.txt). Everything in the game is drawn in code. The
libraries it is built from are in [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt).

---

## License

[PayBack License (PBL) v2.1](LICENSE): free for personal and non-commercial use; commercial use shares its revenue.

---

<div align="center">

<a href="https://breren.com"><img src="assets/brand/breren-logo.svg" width="56" alt="Breren"></a>

Made by **[Breren](https://breren.com)**

</div>
