<div align="center">

# Siltir

### An endless land to explore, reshape and put to work

A sandbox with smooth land that goes on for ever. Discover it, dig it, build on it, and find out how to make it work for
you.

<img src="assets/screenshots/field.png" width="900" alt="A person in a straw hat beside a field of wheat, cabbages and pumpkins, with trees and mountains behind">

[Why Siltir?](#why-siltir) · [A first day](#a-first-day) · [Your data](#privacy-and-your-data) · [Questions](#questions) · [Run from source](#run-from-source)

</div>

> [!NOTE]
> Siltir is at its very beginning and its name is provisional. There is no download yet, and it has only been run on
> Windows. Building, machines and electronics for farms that run by themselves, crafting, cooking, animals, villages,
> enemies and playing together are planned, not built.

---

## Why Siltir?

- **Land without blocks.** Hills, rivers, cliffs and caves are smooth, and you can dig, heap up and level all of it.
- **Every spadeful counts.** One spadeful is always one earth. Put it back and the hole is gone.
- **Nothing is only scenery.** Pick any flower or mushroom, cut the tall grass, fell the trees, break the rocks.
- **Things move by themselves.** What you let go of rolls downhill, floats down rivers and falls into hoppers that fill
  your chests. What to make of that is up to you.
- **Two looks.** Realistic or cartoon: switch whenever you like, the world stays the same.
- **Crops with parents.** Ripe neighbours cross. Keep the best seeds and breed for bigger harvests, faster growth,
  hardiness or colour.
- **Warm and cold places.** Pumpkins like it hot and cabbages don't. Hardy plants let you farm further up the mountain.
- **An endless world from one number.** The same seed always grows the same land. Keep as many worlds as you like.
- **Through your eyes or over your shoulder.** One key switches the view.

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
| Shift | Sneak |
| Left button | Dig, break, pick, harvest |
| Right button | Use what you hold: put it down, level, till, water, sow |
| Middle button | Take what goes with the thing you look at |
| 1 to 9, mouse wheel | Choose one of the nine things on your belt |
| Right button on a door, chest or hopper | Open it. Sneak to build against it instead |
| Q, Ctrl and Q | Throw one of what you hold, or all of it. Walk over things on the ground to pick them up |
| E | Open or close the bag, to choose what goes on the belt |
| F1, F2, F5, F11 | Hide the texts, save a picture, change the view, full screen |
| Esc | Pause: look, language, save and leave |

---

## Privacy and your data

- **No account, no telemetry, no network.** The game never goes online.
- **Your worlds stay on your computer.** They are saved when you pause, when you leave and every two minutes. The
  [development guide](docs/development.md#where-worlds-are-kept) says where.

---

## Questions

<details><summary><b>Is it free?</b></summary>

Yes, for personal and other non-commercial use. Commercial use shares its revenue under the license.
</details>

<details><summary><b>Which computers does it run on?</b></summary>

So far it has been tried on one Windows PC with a GeForce RTX 2060. Other systems come later.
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

The first build takes a while. The [development guide](docs/development.md) has the rest.

---

## Contributing

Contributions are welcome; [CONTRIBUTING.md](CONTRIBUTING.md) explains how. Contributors are recorded in
[CONTRIBUTORS](CONTRIBUTORS), which is also the license's record of revenue shares.

---

## Technical details

| Document | What's in it |
| --- | --- |
| [Development guide](docs/development.md) | Building, checking, taking pictures, where files are kept |
| [Design decisions](docs/design-decisions.md) | Why it is built the way it is |
| [Changelog](CHANGELOG.md) | What changed |

**Built with** Rust and [Bevy](https://bevy.org).

**Credits:** Fira Sans by The Mozilla Foundation and Telefonica S.A., under the
[SIL Open Font License 1.1](assets/fonts/FiraSans-LICENSE.txt). Everything else is drawn in code.

---

## License

[PayBack License (PBL) v2.1](LICENSE): free for personal and non-commercial use; commercial use shares its revenue.

---

<div align="center">

<a href="https://breren.com"><img src="assets/brand/breren-logo.svg" width="56" alt="Breren"></a>

Made by **[Breren](https://breren.com)**

</div>
