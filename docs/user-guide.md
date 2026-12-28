<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 01:56:17.043415
+ Revised: 	2026/12/28 19:51:13.808721
-->

# User guide

[README](../README.md) · **User guide** · [Development guide](development.md) · [Design decisions](design-decisions.md)

How to play Siltir and what to do when something goes wrong. New to it? Read
[the first day](../README.md#a-first-day) first.

[Licence](#licence) · [Worlds](#worlds) · [Keys](#keys) · [The land](#the-land) · [Building](#building) · [Things that move](#things-that-move) · [Crops](#crops) · [Settings](#settings) · [Updates](#updates) · [Your files](#your-files) · [Troubleshooting](#troubleshooting) · [Help](#help)

## Licence

Siltir needs a licence key, which looks like `BRN-XXXX-XXXX-XXXX-XXXX`, once its [trial](#the-trial) is over. Type or
paste it on the licence screen and press **Activate**. **How to get a key** opens the page that says how to get one. This needs internet.

- One key is for one computer. To move it to another, write to ran.hash@proton.me and ask for it to be freed.
- After that the game works for 30 days without internet. Whenever you are online it checks the licence once a day, and the
  30 days begin again.
- **About Siltir** says where your licence stands and until when it works without internet. **Check now** checks it at
  once.
- If the licence stops holding while you play, your world is saved and the game waits on the licence screen. With the
  licence back you are in the same world, paused.
- Without a licence you can still change the language, update the game and read **About Siltir**.

What is sent, all of it to `clavren.breren.com`: when activating, your key, this computer's name and the game's version;
once a day, a signed check with the game's version.

### The trial

The first time Siltir opens with internet, its trial begins by itself and you can play everything without a key.

- Only the time the game is open counts, also in the menus. The start screen, the pause menu and **About Siltir** say how
  much is left.
- Internet is needed only to begin. If there is none, connect and press **Try again**.
- Five minutes before the end the game says so. At the end your world is saved and waits behind the licence screen; with
  a key you go on where you were.
- **Enter a licence key**, beside the time left, opens the licence screen at any time. **Back** or Escape returns to the
  game.
- There is one trial for each computer, for all its Windows accounts and copies of the game. Deleting the game's files
  ends it. A virtual machine has none.

What is sent to `clavren.breren.com`: how long the game was used, a random code for this copy, and a code for the computer
made from Windows' own ID, which can't be turned back into it. No name or email. It is sent when the trial begins, every 15
minutes of use, and once a day after it ended or when there is none.

## Worlds

The start screen lists your worlds, the last one played first. **Create a new world** asks for a name and a seed. The
same seed, a number or words, always grows the same land; leave it empty for a surprise.

A world is saved when you pause, when you leave and every two minutes.

## Keys

| Key | What it does |
| --- | --- |
| W A S D or the arrows | Walk |
| Space | Jump |
| Ctrl, or W twice | Run |
| Shift | Crouch: you go slowly, see from lower down and do not walk off an edge |
| Left button | Dig, break, pick, harvest, take a piece back |
| Right button | Use what you hold, or open the door, chest or hopper you look at |
| Shift and right button | Build against a door, chest or hopper instead of opening it |
| Middle button | Take in hand what goes with the thing you look at |
| 1 to 9, mouse wheel | Choose a place on the belt |
| Q | Throw one of what you hold; with Ctrl, all of it |
| E | Open or close the bag, a chest or a hopper |
| F1 | Hide or show the texts |
| F2 | Save a picture |
| F5 | Change the view: your eyes, over the shoulder, from the front |
| F11 | Full screen |
| Esc | Pause, or close what is open |

In the bag, click a thing to put it in the chosen place of the belt, or point at it and press 1 to 9. In a chest, a
click moves all of a thing and Shift with a click moves one.

## The land

Every spadeful goes into your bag, one earth at a time, and what you put back is exactly what you took. Turf turns into
plain soil when it is dug. Whatever stood there goes into the bag too, a sown crop as its seed. The rake levels the
ground, which is the easy way to a flat place for a house or a field.

Flowers, tall grass, mushrooms and sticks can be picked with anything and come back after four days of the game. Rocks,
pebbles and trees do not come back. A tree only falls to the axe. A day lasts 20 minutes.

## Building

Pieces are made of what you gather. Open the bag, choose one, and a see-through copy shows where it will stand; it turns
red where it cannot. Taking a piece back returns everything it cost, so nothing is lost by trying.

A chest holds 1,728 things and a hopper 320.

## Things that move

Whatever is thrown or let go of is really there:

- It falls, and rolls down slopes that are steep enough.
- Plants, wood and seeds float, and rivers carry them. Earth and pebbles sink.
- A hopper swallows what falls into it and passes it down, to a chest, to another hopper, or out into the open when there is nothing
  below.
- A hopper under a chest empties the chest, one thing at a time.

Things only move, and hoppers only work, within about 100 metres of you. A world keeps at most 1,000 heaps on the
ground; past that, the oldest ones disappear.

## Crops

Till with the hoe, sow, water. One watering lasts five minutes, and beside a river or lake crops need no watering. Dry soil
only slows a plant down.

| Crop | Grows best at |
| --- | --- |
| Wheat | 8 to 28 degrees |
| Cabbage | 3 to 22 degrees |
| Pumpkin | 14 to 34 degrees |
| Duskbell | 6 to 24 degrees |

Outside that a plant slows down and then stops, but never dies. It is colder higher up and at night.

**Breeding.** When you harvest a ripe plant beside ripe plants of its kind, its seeds have two parents. A child gets one
half of every trait from each, and now and then a small change. The traits are bounty (a bigger harvest), vigour (grows
faster), hardiness (minds cold, heat and drought less) and hue (colour). Sow the best beside the best.

## Settings

The game opens in the language picked in the installer; the portable copy takes the language of Windows. The **look**
(realistic or cartoon) and the **language** are on the start screen and in the pause menu. Both can be
changed at any time and are remembered. The **field of view** is a slider in the pause menu, from 30 to 110 degrees; 70 is
the usual one. Light or dark menus follow your system.

## Updates

Siltir looks for a new version when it starts and once an hour. When there is one, a strip at the foot of the start
screen and the pause menu says so. It never appears while you play.

- **Update and restart** downloads it, checks its signature, saves your world and starts the new version. If you went
  back to your world meanwhile, it waits until you leave it or choose **Restart now**.
- **Skip this version** stops offering that one. **About Siltir** can offer it again.
- **About Siltir › Check automatically** turns the search off. **Check now** still works.

If the game was installed for everyone on the computer, Windows asks for administrator permission.

## Your files

Everything is in one folder, `%APPDATA%\Siltir\data`: `worlds` has a folder for each world, `pictures` what F2 saved, and
`settings.json` your settings. The licence and the trial are kept apart, in `%APPDATA%\Breren\siltir`, encrypted for
your Windows account: a copy does not work on another computer or account. To back up your worlds, copy the folder while
the game is closed. Uninstalling leaves it alone; delete it by hand if you want nothing left.

## Troubleshooting

| What you see | What to do |
| --- | --- |
| Windows says the publisher is unknown | Choose **More info**, then **Run anyway**. The README says how to [check that a download is genuine](../README.md#download-and-install) |
| Nothing for a while on the first start | The graphics driver is preparing the game. Later starts are quicker |
| "A newer version of Siltir made this world" | Update the game. The world is not touched |
| "This world could not be read" | It was left as it is. Report it, and keep a copy of its folder |
| "This world is already open in another Siltir" | Close the other window of the game first |
| "The world could not be saved" | Make room on the disk, then pause again to save. Closing the game a second time leaves without saving |
| "That isn't a Siltir licence key" | Compare it with the one you received, or paste it. A key for another program doesn't work here |
| "This key is already in use on another computer" | One key is for one computer. Write to ran.hash@proton.me to have it freed |
| "Siltir needs to confirm its licence online" | It has been 30 days without internet, or the computer's clock was set back. Connect and press **Check now** |
| "Connect to the internet to start the trial" | The trial needs internet to begin. Connect and press **Try again**, or enter a key |
| "The trial doesn't work in a virtual machine" | Play on the computer itself, or enter a key |
| "The licence server can't be reached" | Check your connection, and that nothing blocks `clavren.breren.com` |
| "Couldn't check for updates" | The line gives the reason for each site. Try again later, or download from the [releases page](https://github.com/Ran-n/siltir/releases) |
| "…didn't match its checksum" or "…isn't signed with Siltir's release key" | Nothing was installed. Download it by hand from the releases page |
| "…its installer stopped before it finished" | The line says where its log is. Run the installer by hand |
| The game stutters | Update your graphics driver and make the window smaller |
| "The graphics card ran out of memory…" | The message says whether your world was saved. Close other programs that use the graphics card, or play in a smaller window (F11) |
| "Something went wrong…" | The message says where the log is: add it to your report. If it speaks of the graphics, update your graphics driver |

The game keeps a log in `%APPDATA%\Siltir\data`: `siltir.log` of this run and `siltir-before.log` of the one before. It
stays on your computer. After a crash, add it to your report; it can hold the names of your folders.

## Help

[Reporting Bugs](../CONTRIBUTING.md#reporting-bugs) says what to include. Open an issue on
[GitHub](https://github.com/Ran-n/siltir/issues) or [GitLab](https://gitlab.com/Ran-n/siltir/-/issues).
