<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 01:56:17.073882
+ Revised: 	2026/12/28 22:31:02.541394
-->

# Design decisions

[README](../README.md) · [User guide](user-guide.md) · [Development guide](development.md) · **Design decisions**

## The engine: Bevy

Siltir is written in Rust with [Bevy](https://bevy.org) 0.20. Of the Rust engines it is the fullest: free, active, made
for large 3D worlds, with sun, shadows and a physically based sky built in.

What it costs: there is no ready-made road to consoles, and each new version of Bevy changes code that uses it. So the
world, the farming, the breeding and the saves live in crates that know nothing of Bevy (`crates/model/`). They can be
tested without a screen and would survive a change of engine.

## Smooth land that still counts

The land looks smooth but is a hidden grid of half-metre cells, each holding 0 to 255 units of ground. One spadeful is
always 1,020 units, shared out in a bowl around the point aimed at. What leaves the land is exactly what enters the bag,
so digging a hole and filling it again never gains or loses anything. The surface is drawn through the grid with the
surface nets method.

The land is a full volume and not a height map, because caves and tunnels need ground above them. The noise that cuts the
caves is turned away from the axes of the world, because caves follow its grid and would open pits with ruler-straight
walls. They narrow to nothing towards the water, so none ends in a sheer wall at the bank.

## Nothing is only scenery

Whatever stands or lies on the land comes from the world crate, one thing at most on each square: trees and rocks in
`scatter`, tall grass, flowers, mushrooms, sticks and pebbles in `wild`. What is drawn and what a player can take are
the same list, so the drawing code never invents anything of its own. Only short grass is left out: it is part of the
turf and comes up with the spade.

## Two looks, one world

The realistic and the cartoon look share every rule and every place in the world. They differ in shapes, colours and a
number the shaders read. Nearly everything drawn depends on the look, so switching draws the whole world again instead of
patching each part. Closing a world takes the same road.

The cost: everything new needs drawing twice.

## Saves hold only what changed

The land and all that grows on it come back from the seed, so a save holds the seed, the changed cells, what was picked
or felled, the fields and the player. The cost: from 0.1.1, the first published version, on, the code that grows the land may never change its result,
or old worlds would no longer fit their changes. Tests compare heights and what lies underground with recorded ones for
that reason.

## Everything is a deed

Players change the world only through deeds (`siltir-realm`): dig, fill, level, till, sow, water, harvest,
gather, strike, lay, build, take down and swing (a door). Playing
together can then send deeds between computers instead of the state of the world.

## The window opens with its first picture

Windows paints a new window white until something is drawn in it, and the graphics card takes about half a second to get
ready. The window is therefore made hidden and shown once the first screen is in it.

## Crouching keeps to the edge

While Shift is held the feet do not go where the ground is more than 0.6 metres lower or too steep to stand on, and along
an edge they go on. The body may lean 14 centimetres out, so that the side of a block can be seen and built against. The
land is smooth, so an edge is judged by how level the ground is and not only by how far down it is.

## Sixty pictures a second, and fewer when nobody looks

The screen alone set the pace before, so on a screen of 120 or 144 Hz the graphics card worked at full power, behind menus
too. Now the game draws at most 60 pictures a second, 30 behind the pause menu and 10 while another window is in front.
The land may grow at 120, because it grows a little with every picture and somebody waits for it.

## What a picture costs

Measured on 2026-12-28 on an RTX 2060 at 2560 x 1440: 12 to 14 ms in the cartoon look and 15 to 19 in the realistic one,
which keeps that card busy all the time; 2.2 GB of memory and 1.45 GB on the card, flat while walking. These choices got it there:

- The land's meshes live only on the card. The copies in ordinary memory took as much again.
- The ground works out noise only where it shows: no cracks where grass grows, no grains far away.
- Light doesn't shine through leaves. It cost 3 ms, and nobody could tell the pictures apart.
- Trees keep their fine shape up to 58 metres. Changing sooner saved as much, but it showed.

`siltir-look` tells these costs for every picture. Measure with `"window": true`: without a window nothing holds the game
back, and when the card is slower than the game, unfinished frames pile up in memory by the gigabyte.

## A failure is told and not only suffered

When the graphics card reports an error, such as having no memory left, Bevy closes the game without a word, and Windows
notes nothing. Siltir saves the world first, closes, and says why in a message of the system, because it can no longer
draw one of its own. The drawing thread can also break by itself; the engine then closes the game before any other system
runs, so the save hangs on the very step that finds out. A log file is kept beside the worlds for the same reason. Going on after such an error is possible in
Bevy, but every part that holds something on the card would have to make it again.

## Near and far

Real, diggable ground is drawn only around the player. Beyond it lie coarser and coarser sheets out to nine kilometres. A
sheet is replaced only once everything finer under it is ready, so no hole ever shows.

## Temperature

Every place has a temperature worked out from the seed, the height and the hour. Nothing is stored, so it costs nothing
in saves. Crops slow down and stop outside the range they like but never die of it: losing a field overnight would punish
players for being elsewhere, building or exploring. The land around the start is always mild.

## A sandbox with even sides

Building, automatic farms, discovering land, mining and crafting, and creatures and fighting weigh the same. A new part
is judged by what it adds to the others, and no side is built out while another has nothing.

## Players build the machines

A farm here is a build that gathers something by itself. The game has no finished farm to place: it has rules the world
follows and single parts, and a farm is what a player makes of them. Four things move a farm: water and falling, signals
through wires, turning shafts and belts, and creatures that work. Parts must therefore act the same way every time, so
that a build that works once works always.

Work happens only near players. A far-off farm goes on only if its builder also builds the contraption that keeps its
chunks awake, which makes that a goal of its own and keeps large worlds light. None of this is built yet, and today
fields still grow at any distance.

## Smooth land, pieces on a grid

What players build stands on a grid of whole metres, and half metres upwards, although the land under it is smooth.
Pieces then always meet without gaps, and machines made of them can work the same everywhere. On uneven ground a piece
sinks in a little instead of standing over it.

A piece is made straight from what is in the bag, without a crafting step, and taking it down gives back exactly what it
cost. Trying things out is free, which is what building is about.

## Chests count things, not places

A chest holds 1,728 things of any mix, and there are no stacks to sort. One earth counts as one thing.
Everything that moves goods goes through `Good` and the same hand-over function, so whatever later fills or empties a
chest by itself (hoppers, belts, creatures) cannot lose or double anything. A chest that is taken down gives its contents
to whoever takes it down.

## Loose things follow a clock of their own

Whatever is thrown or let out lies in the world as a pile of one kind and moves in steps of 1/20 second, whatever the
speed of the screen, and nothing about it is by chance. The same build therefore does the same thing on every computer.

- Slopes steeper than about 19 degrees make things roll. That is why stairs and roofs work as slides and a floor does not.
- What grew floats, and what came out of the ground sinks. A river's current takes only what floats, so water sorts.
- The current follows the middle of the river and never turns back. Lakes stand still. Players cannot place water yet.
- Alike things that lie on the same metre join, so nothing has to vanish with time. Only when there are more than 1,000
  piles in a world does the oldest go.
- Piles and hoppers only move within 96 metres of a player.

A hopper lets things out below and nowhere else. To send them sideways one builds a slope, so that the way things go can
always be seen. It passes one thing every 0.4 seconds.

## The game updates itself

Every copy looks for new versions on GitHub and GitLab and can install them, so that a fix reaches everyone who plays.
Both forges are asked every time, because either can be down.

A new version counts only when it is signed. Each release file has a signature in
[minisign](https://jedisct1.github.io/minisign/)'s format that names the version, the file and its BLAKE3 hash. The game
checks that statement before it downloads a byte and the file itself afterwards, against two public keys built into it.
The second key is a backup, for the day the first is lost or stolen.

A portable copy replaces its own program. An installed one runs the new version's installer, so that shortcuts and the
uninstaller are renewed too; a copy for all users asks for administrator permission for it.

Nobody is thrown out of a world. The offer is shown on the start screen and in the pause menu only. If the download ends
while someone plays, the update waits until they leave or choose to restart, and the world is saved first.

The updater knows nothing of Bevy. The game calls it ten times a second and draws what it has to say.

What this does not cover: the first download is not signed for Windows itself, there is no way back to an older version,
and a forge that lies about having a newer version makes the update fail instead of falling back to the other one.

## Without a licence the world waits

Nothing can be played without a licence key or a trial that runs. While neither holds, the game is in a stage of its own, `Locked`, and a
system that runs after all the others keeps it there, so that no other part has to ask about the licence. The start screen
is a stage too, so it is out of reach.

A world that is open stays in memory, saved and standing still, behind a screen that covers it. Closing it instead would
have needed a way out for a save that fails, and players would come back to another place than they left. Quitting saves it
as always.

What still works is what a stuck copy needs to get out: the language, the page about the game with the updates, and
quitting. The game has no settings page, so the licence stands on the page about the game.

The trial is Clavren's: its client counts the time and its server knows the computer, so nothing of that is written again
here. What is left shows only in the menus, because the world has no room for it while someone plays; the one thing that is
said over the world is the warning before the end. The licence screen can also be opened while the trial runs. It is the
same stage, which gives the world back in the same way.

A game run with a folder of its own (`SILTIR_DATA_DIR`) has no trial. A computer has one, for the copy that begins it, so a
test in a scratch folder would leave the installed game without.

A key can only be saved on Windows, the one system Siltir is released for. Elsewhere activating fails until that system's
own protected store is supported, because a plain file could be copied.

## The installer is tested without drawing

GitHub's Windows computers have no graphics card, so Windows draws the game with the processor there. In 10 of 16 runs of
the installer test the computer then stopped answering as the game was opened or closed, on Windows Server 2022 and 2025
alike, and took the release with it. The test needs a running game with a window, not its picture, so on those computers
the game runs with `SILTIR_NO_DRAWING`. On the maintainer's computer the same test draws.

That makes it rare, not impossible: without drawing it still happened in 1 of 12 runs, on Windows Server 2025. What goes
wrong inside those computers is not known. The same test has never done it on a real computer.

## The language picked last wins

The installer writes its language, the time and the Windows account in `siltir-language.txt` beside the program, and the
game takes each such pick over once. So a new install opens the game in the language picked there, also over old settings,
and what the player chooses in the game afterwards stays. Silent runs, such as the game's own updates, pick nothing
unless `/LANG` says so. On a shared computer the pick decides only for the person at the screen; the others keep theirs, or start in the installer's
language if they never chose one.

## Folders

`crates/<layer>/<name>`, one crate per subject:

```
siltir/
├── crates/
│   ├── app/siltir/            starts the game; the only crate that knows all the others
│   ├── model/                 rules and data, without the engine
│   │   ├── world/                land, caves, plants that grow wild, temperature
│   │   ├── heredity/             traits and breeding
│   │   ├── building/             the pieces players build with, and where they stand
│   │   ├── farming/              crops, fields, seeds
│   │   ├── player/               walking and swimming
│   │   ├── realm/                one world with everything in it, the deeds that change it, and what moves by itself
│   │   ├── language/             every text, in every language
│   │   ├── save/                 worlds on disk
│   │   ├── update/               releases, signatures, downloads and putting a new version in place
│   │   ├── licence/              the licence key: whom to ask, and what the answers mean
│   │   └── about/                who makes the game, its links, and the licences it carries
│   ├── ui/                    what is drawn, with Bevy
│   │   ├── shared/               the world being played, shapes and pictures made in code
│   │   ├── land/  nature/  building/  goods/  farming/  animals/  player/  screen/
│   │   ├── licence/              the screen that asks for a key, the lock, and what is left of the trial
│   │   └── update/               the updater on the player's side, and the page about the game
│   ├── platform/              the computer underneath
│   │   ├── storage/              folders and settings
│   │   ├── network/              requests over HTTPS
│   │   └── desktop/              what only Windows does: administrator rights, installed programs
│   └── tools/
│       ├── look/                 takes pictures of the game without a window
│       ├── sign/                 makes release keys and signs releases
│       ├── asset-name/           the names of the release files
│       └── test-forge/           a small server for the updater's tests
├── assets/  docs/
├── packaging/  scripts/          the installer, and the steps of a release
```

`app` depends on everything, `ui` on `model`, `model` on other `model` crates only, except `update`, which needs
`platform` for its downloads and for replacing a running program. Parts of the screen talk through
messages and shared resources, never to each other directly; the exceptions are `nature`, which grows grass on the
surfaces `land` draws, `licence` and `update`, which use the buttons of `screen`, `update`, which shows the licence on the
page about the game, and the picture tool.

The engine's guides put everything in one crate. This layout splits by subject because a change then rebuilds only its
own crate and those above it.
