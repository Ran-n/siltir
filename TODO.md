<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 09:53:44.192199
+ Revised: 	2026/12/28 09:53:51.086249
-->

# TODO

The planned work. Each item is self-contained: reading it alone is enough to
implement it fully, without asking anything. Work top to bottom unless an item
says otherwise. Ideas not planned yet live in `BACKLOG.md`.

| To do | Backlog |
|:-----:|:-------:|
| **2** | **0** |

Next item number: 3

## Index

- [1. Find out why GitHub's computers freeze in the installer test](#1-find-out-why-githubs-computers-freeze-in-the-installer-test)
- [2. Test updating from the last release](#2-test-updating-from-the-last-release)

## Adding an item

- Write for someone who has never seen the conversation: what happens today,
  what should happen instead, and why each non-obvious decision was made.
- Be concrete: real file paths, names, sizes, colours, keys. No open "maybe";
  if the implementer must choose, say how to choose and how to check.
- Use the template below. Implementation is a numbered list of steps in the
  order to do them; Done when is a checklist.
- Number it with "Next item number" above, then increase that number.
- File order is priority: the first item is the next one to do.
- Numbers ascend in file order. Deleting leaves a gap; when adding at the top
  or moving an item breaks the order, renumber every item in file order (from
  the lowest number in use) and update every reference to them.
- Keep the Index in file order: one `- [<n>. title](#anchor)` line per item;
  update it whenever an item is added, retitled, moved or deleted.
- Keep the count table above the Index equal to the items here and in
  `BACKLOG.md`, in both files; update it whenever an item is added, deleted,
  promoted or parked.
- Screenshots go in `docs/todo/<n>-<slug>.png`, linked from the item.
- Split anything bigger than one sitting into items that ship alone.

## Implementing an item

1. Read the whole item and every file it names; check `git status` first.
2. If the code has drifted from the item, adapt and note it; if the item
   contradicts a newer decision, ask before building.
3. Do the Implementation steps in order.
4. Write the listed tests, plus any others the change needs.
5. Lint, format, update file headers and run the tests for what changed; run the
   full suite once at the end, on the final code. Fix until clean.
6. For visible changes, run the app and check it in the states the item names.
7. Update the listed docs; write the changelog line when committing.
8. Tick every Done when line, with evidence.
9. Delete the item, its Index line and its screenshots; add follow-up work as
   new items here and do them in the same run (`BACKLOG.md` only for a
   genuinely unplanned new idea, never for follow-ups).

## Template

```markdown
## <n>. <short imperative title>

**Why:** what happens today and what is wrong with it.
**Goal:** the result, as the user will see it.

### Behaviour
- One bullet per case, edge cases included.

### Out of scope
- What this item deliberately doesn't change.

### Implementation
1. `<path>`: what changes and why.

### Tests
- `<test file>`: each case and what it proves.

### Docs
- `<doc file>`: what to change. Changelog: "<line>".

### Done when
- [ ] Checkable result.
```

---

## 1. Find out why GitHub's computers freeze in the installer test

**Why:** the release job runs `packaging/windows/test-installer.ps1`, and the whole computer sometimes stops answering
during it: "The hosted runner lost communication with the server", and no logs are left. Seen on 2026-12-28 in 10 of 16
runs with the game drawing (Windows' software graphics, since there is no graphics card) and in 1 of 12 with
`SILTIR_NO_DRAWING` set, that one on `windows-2025`. Drawing makes it likely but is not the whole cause. In all eight
freezes whose progress was recorded, the last report came while Setup was closing a running copy, or finishing the update
that reopens the game. None came during a plain install or uninstall. It still happened with the test
held to two of the four cores, and once with it at a lower priority.
**Goal:** the cause is known, and either the game or Setup is fixed or the reason is written down as GitHub's own.

### Behaviour
- The installer test passes 24 times in a row on `windows-2022` and on `windows-2025`, without drawing.

### Out of scope
- Drawing on those computers: they have no graphics card, and players do.

### Implementation
1. On a temporary branch, make a workflow that builds the setup once, shares it as an artifact and runs the test in a
   matrix with `timeout-minutes: 8`. Nothing can be read from a frozen computer, so report from outside it: post a commit
   status every second with the last line of the test and the processes running.
2. Report finer steps than the test prints: before and after each `Start-Process`, and Setup's own log (`/LOG`).
3. Change one thing at a time: a copy stopped with `Kill` against one closed normally, `CloseApplications=no` in
   `packaging/windows/siltir.iss` with the test closing the copy itself, and a game without sound and gamepads.
4. Fix the cause where it is. Delete the branch and its runs.

### Tests
- The matrix itself. A cause in the game or in Setup gets a test of its own.

### Docs
- `docs/design-decisions.md`, "The installer is tested without drawing": the cause, in place of "is not known".

### Done when
- [ ] 48 runs without drawing pass, or the cause is shown to be outside the game and Setup.

## 2. Test updating from the last release

**Why:** `packaging/windows/test-installer.ps1` installs one version over itself. Nothing automatic installs a new version
over an older one, which is what every player does.
**Goal:** a release that breaks the step from the version before it fails its test.

### Behaviour
- The last published setup is installed, a world is put in its data folder, and the new setup goes over it: one record in
  Installed apps with the new version, the same shortcuts, and the world still there.
- Without an older setup the step is skipped and says so.

### Out of scope
- Versions before the last one.

### Implementation
1. `packaging/windows/test-installer.ps1`: add `[string]$Previous`, the path of the older setup. When it is given, install
   it first, check that its record has its own version, install the new setup over it with the same silent arguments, and
   call `Test-Installed`.
2. `.github/workflows/release.yml`: before the test, fetch the last release's setup with `gh release download` and check
   its `.b3`; pass its path. The first release after 0.1.1 is the first that can use it.

### Tests
- The step itself, run by hand once with the 0.1.1 setup.

### Docs
- `docs/development.md`, "Releases": the new parameter.

### Done when
- [ ] The release workflow installs the last release and updates it to the new one.
