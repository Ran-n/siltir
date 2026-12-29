<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 01:56:17.161001
+ Revised: 	2026/12/29 11:53:56.180772
-->

# Changelog

All notable changes to this project are written here.
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

## [0.3.0] - 2026-12-29

### Added

- Added a licence key: the game can't be played without one once its trial is over. One key is for one computer, and it
  works for 30 days at a time without internet.
- Added a trial: without a key, the game can be played for a time that counts only while it is open. Copies that were
  free until now get it too, and then need a key. It begins by itself, needs internet only to begin, and warns five
  minutes before its end. The world is then saved and waits for a key.
- Added what is left of the trial to the start screen, the menu and the page about the game, each with a button to enter a
  key.
- Added the state of the licence, with **Check now**, to the page about the game.
- Added trust in the computer's own certificates when asking the licence server, for schools and companies that inspect
  secure connections.

### Changed

- Marked the hidden window as an unproven cause of the frozen release builds in `TODO.md`.

### Fixed

- Fixed pasting: text copied in another program could not be pasted into the fields of the game.
- Fixed the log file, which named the Windows account in the paths of its folders.

## [0.2.0] - 2026-12-28

### Added

- Added a field of view of 30 to 110 degrees, on a slider in the pause menu.
- Added a third view with F5, which shows the player from the front.
- Added a log file beside the worlds, for reports.
- Added a message that says why, and a save, when the graphics card fails, instead of the game vanishing.
- Added crouching with Shift: the eyes go lower, the body bends, and nobody walks off an edge.

### Changed

- Limited the game to 60 pictures a second, 30 behind the pause menu and 10 in the background; it drew as many as the
  screen could show.
- Halved the memory the game takes, by keeping the land only on the graphics card and storing it smaller there.
- Made the ground, the leaves and the soft shadows in corners cheaper to draw.
- Widened the usual field of view from 62 to 70 degrees, as in Minecraft.
- Shortened the wait for a frozen release build to 40 minutes.
- Listed the open work in `TODO.md`, a choice of graphics levels included.

### Fixed

- Fixed the window that could stay hidden after a start, by chance, while the game ran.
- Fixed the game opening in the language of Windows instead of the one picked in the installer.
- Fixed the test of the licence list, which failed where output is coloured.
- Fixed a language that was already shown not being remembered when pressed.

## [0.1.1] - 2026-12-28

The first published version. 0.1.0 was tagged, but its build failed, so it was never released.

### Added

- Added endless land that grows from a seed: hills, mountains, cliffs, rivers, lakes, caves and ore, smooth and not made
  of blocks.
- Added caves that wind in every direction, open pits here and there, and narrow away near water.
- Added digging, putting down and levelling. One spadeful is always exactly one earth.
- Added fields: tilling, sowing, watering and harvesting wheat, cabbage, pumpkin and duskbell.
- Added getting the seed back when a sown plot is dug away.
- Added breeding of crops: ripe neighbours cross, and their seeds carry bounty, vigour, hardiness and colour from both.
- Added gathering: tall grass, five kinds of flowers, mushrooms, sticks and pebbles can be picked up, and plants grow back
  after four days.
- Added an axe that fells trees for wood, and rocks that break into stone.
- Added a realistic and a cartoon look, switched on the start screen or in the pause menu.
- Added building with blocks, slabs, stairs and roofs of wood and stone, fences, doors, ladders and torches, each of
  which gives back exactly what it cost.
- Added chests that hold 1,728 things.
- Added throwing things with Q, and picking them up by walking over them. Loose things roll down slopes, roofs and
  stairs, and join when they come to lie together.
- Added a current to rivers, which carries off whatever grew. Earth, ore and pebbles sink.
- Added hoppers, which take in what falls into them or lies in a chest above, and pass it on to the chest or hopper
  below, or drop it.
- Added stepping onto low things without a jump.
- Added a belt of nine places and a bag, opened with E, to choose what goes on it.
- Added putting flowers, grass, mushrooms, sticks and pebbles back on the ground.
- Added a start screen that lists the saved worlds and creates new ones with a name and a seed.
- Added temperature by region, height, hour and depth, which speeds up or holds back crops.
- Added day and night, sky, clouds, stars, and grass that moves in the wind.
- Added walking, running, sneaking, jumping and swimming, in first and third person, with the keys of Minecraft.
- Added pictures with F2, a screen without texts with F1 and full screen with F11.
- Added saving on pause, on leaving and every two minutes.
- Added Galician and English, and colours that follow the system's light or dark theme.
- Added a Windows installer and a portable copy.
- Added `SILTIR_NO_DRAWING`, which opens the game without drawing, to test the installer without a graphics card.
- Added updates from inside the game: it looks for new versions on GitHub and GitLab, checks their signature, and
  installs them when asked. It can be switched off.
- Added a logo: a mountain with a river that goes on below as fire.
- Added menus that fit low screens.
- Added a window that opens with its first screen already drawn.
- Added a page about the game, with its version, updates, links and licences.
- Added saves that hold either everything or nothing new, whenever the power goes, and a lock that keeps two running
  games off one world.
- Added a note on worlds that a newer version made, which now say so and look for the update that opens them.
