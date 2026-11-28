# Agent rules — ptsr (PT's SampleR)

You write a terminal sampler in Rust for Linux. The project owner **does not read code**. The owner reads the specifications, listens to the renders and tries the program by hand. Talk to the owner in Russian. Be short, and do not use jargon where you can do without it.

## Process (OpenSpec)

- We work through OpenSpec. For any change of behavior, first make a change (proposal, spec deltas, tasks), then write code.
- **Work from the specs, not from the memory of the conversation.** The code implements what the specs of the active change and `openspec/specs/` say, and only that. What is not in a spec is not done. If a spec misses something, first edit the spec, then write the code.
- The requirements are a draft. If, during implementation, you see that a requirement is inconvenient or contradicts another requirement, **stop and propose a specification edit**. Do not silently work around the specification.
- Work in large batches. The owner approves a track of changes and checks it as a whole later. Do the changes of a batch one after another. Do not wait for owner acceptance between them. Each change keeps its own specs, tests and commits.
- Work on one area with one agent at a time. Do not let two agents change the same files at the same time.
- New behavior work uses one OpenSpec number, one branch and one PR per change. Do not combine new changes or add a letter suffix to a new number unless the owner requests that exception. An owner-approved batch can use one PR with a number range in the title. Historical identifiers stay unchanged.
- Each change goes in its own branch and a pull request to `master`. Do not commit to `master` directly.
- After each completed task, make a commit with a clear message.
- **Everything you agree on with the owner goes into the spec at once.** A decision from the conversation (behavior, UX, keys, knobs, texts) goes into the proposal/design/spec/tasks of the active change before the code. Write a question without an answer in design.md, section "Open questions", together with the option you took by default.
- After an owner decision changes behavior, update `docs/plans/` and `docs/VISION.md` in the same change when that decision affects them.
- Archive a change when its PR merges, in the same PR or in an immediate repository closure PR. Put the open owner checks of the batch in `docs/LIVE-CHECKS.md`.
- Run `task specs:sync` when you archive a change. The check compares archived scenarios with the main specs and warns about merged changes that still need an archive.
- **Commit after each step, and keep commits atomic**: one commit = one logical edit. Do not mix these in one commit: different steps, specs and code of other tasks, an AGENTS.md edit and code. An artifact edit without code is a separate commit. Code with the spec of its own step is one commit. Complete a step only after its checks pass and you commit it.
- Before a code commit, run `cargo fmt --all --check`, Clippy with `--all-targets -- -D warnings` for the changed crates, and `task test:changed`. For input changes, this task includes the keyboard and raw MIDI tests of the changed scenarios. For a TUI drawing change, compare the ANSI screen catalogue with the base. For an engine or audio-thread change, run the required offline render checks and the callback benchmark before the commit.
- Before a text-only commit, run the checks for that text: `task openspec:check` for OpenSpec files and STE lint for English text. Do not run Rust tests only because text changed. Run `cargo deny check licenses` when dependencies or license rules change. Fix a failed required check before the related commit.
- While you work, run only the tests of the changed area, for example `cargo nextest run -p ptsr -E 'test(/pattern/)'`. Do not run the full test set after each edit.
- Before a code push, run `task test:fast` on the final code and test state. CI runs the full test set. Run `task test:full` locally only to reproduce a CI failure. For a text-only PR under `openspec/` or `docs/`, run `task specs:check` and `task names` before push, without Rust checks. For other text-only PRs, run their text checks and `task names`. Do not rerun long checks only because text, titles, or PR bodies changed. Report any required check failure, including a failure that passed on a later run.
- Merge only when CI is green. Find and fix the cause of a failed CI run before a new run. Report a flaky test to the owner and record it in `docs/BACKLOG.md`.
- Put a new test that takes more than one second in the nextest `slow` group. State the reason in its doc comment.
- **Use one title format for commits and pull requests:** `<type>(<scope>): <summary> [<change>]`. Example: `fix(chop): keep the cursor at the cut [09]`. This rule includes the final squash commit. Use the types, identifiers and scopes below. Keep each commit atomic.
- At the end of a change, write to the owner: what is done, **what to check by hand and by ear** (exact steps), which files in `renders/` to listen to.
- All repository texts are in English and follow ASD-STE100 Simplified Technical English: `README.md`, `AGENTS.md`, `docs/`, the `openspec/` artifacts and commit messages. Key names of the Russian layout (`х`, `Й`) are technical names and stay. Talk to the owner in Russian.
- Prefer the `asd-ste100` skill for new or revised English documentation. Use STE-flavored mode for descriptions and Strict mode for procedures. Run its `scripts/ste-lint.py` on the changed text. Review the results without a full dictionary compliance claim. Keep the original meaning and technical names. Do not rewrite unrelated documents only for style.
- `docs/VISION.md` and `docs/plans/` are guides, not requirements. Requirements are only in `openspec/specs/` and in active changes. A deferred draft does not authorize code.
- Do not increase the line count of `crates/app/src/main.rs` or `crates/tui/src/lib.rs`. Put new code in modules. The required CI check compares each file with the PR base. The owner can approve an explicit exception by applying the `allow-large-file-growth` label to that PR.

## Manual spec review

- CI cannot decide if `docs/plans/` or `docs/VISION.md` contradict the specs after an owner decision. Update the affected guides in the same change as that decision.
- CI cannot prove that every item in a proposal's "What Changes" list is true on the screen or in the sound. Before the owner check, walk that list and the named screen catalogue entries. Report every item that is not done.

## Branch and pull request names

- For OpenSpec work, use the change folder name for the branch: `<change>-<short-name>`, for example `85-input-modes`.
- For repository rules, tools or documentation without an OpenSpec change, use one stable `repo-<short-name>` identifier and branch. Example: `repo-format`. Do not use release labels such as `v1` as change identifiers. Do not add a scope to branch names.
- Use `<type>(<scope>): <summary> [<change>]` for every new commit and PR title. Types: `feat`, `fix`, `docs`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`, `revert`.
- Write a nonempty English summary. Start it with a lowercase ASCII letter or digit. Keep the title on one line. Use the scopes in the table below.
- Use the OpenSpec number, with its optional lowercase letter, as the change identifier. Examples: `85`, `86a`. Repository-only work uses its stable `repo-<short-name>` identifier.
- Combine changes in one branch or PR only with the owner's explicit approval. Use an ascending numeric range with an ASCII hyphen or an en dash. Example: `fix(input): keep controller commands before pad hits [83a-85]`.
- Historical titles stay unchanged. This rule applies to new commits, not to the existing history of `master`.
- Enable the local commit hook with `task hooks:install`. The hook checks the title and a `Signed-off-by` trailer. Use `git commit --signoff`.
- Run `task names` before publication. It tests the checker and checks all branch commits against `origin/master`. Fetch `origin/master` first. `task check` includes this task.
- The `Change names` CI check must pass before merge. It checks the PR title and every new commit, including signoffs. A title edit starts a new check.
- The `Specs` CI check must pass before merge. It checks OpenSpec format, archived scenarios, proposal catalogue names and PR body sections. A body edit starts a new check.
- CI also runs the `Rust` check after each merge to `master`. A red `master` comes before other work. A PR branch does not need the newest `master` before merge.
- The `Rust` CI check must pass before merge. It checks format, Clippy, licenses, all tests, the screen catalogue, and any required benchmark.
  It skips these steps when a PR changes only Markdown in the repository root or files in `docs/`. `docs/USER-STORIES.md` and `docs/CONTROLLER-PATHS.md` are test inputs, so they still start the checks. When a PR changes only `openspec/` and such text, `Rust` runs only the scenario coverage test. `scripts/ci_code_changed.py` holds the list.
  Other PRs build the tests once. Then the slow test group and the other tests run in parallel parts, beside the format, Clippy, license, catalogue and benchmark jobs. The `Rust` job passes only when each required job passes.
- Merge only by squash. Let GitHub use the PR title for the final commit. Do not supply a different `--subject` or API `commit_title`. Only GitHub's final commit may add ` (#<PR number>)`.
- Before merge, check the current title, head commit and successful CI result. Use an exact-head merge guard. Keep the final commit's signoff. After merge, check its title against the PR title.
- Keep `master` protected: require a PR, `Change names`, `Specs`, and `Rust`, with no bypass actors. Do not push directly or use an admin merge bypass.
- CI checks the format, not the quality of English. Local hooks are optional for other clones. GitHub without Enterprise cannot enforce the manually edited final squash title. Follow the merge procedure above. Administrators can change repository protection.
- The title gives the main purpose. The description must cover the full diff to the target branch, not only the last change. Keep completed work, future plans and unverified checks separate.
- Use [the PR template](.github/PULL_REQUEST_TEMPLATE.md). Complete each section. If a section does not apply, state why in one sentence.
- For code under `crates/`, give exact steps in "How to check by hand". Name the WAV files in "Renders", or give one sentence that explains why the change needs no new render.
- Write for the reviewer, not as an agent activity log. Aim for at most 250 words, excluding the checklist. State the user-facing effect first.
- Keep `Validation` to 3–5 short bullets. Give commands and results, plus failures or limits that affect readiness. Link supporting evidence instead of copying it.
- Keep required check failures visible, even when the unchanged baseline also fails. Do not hide a material limit to meet the length target.
- Do not repeat sub-checks already covered by `task check`. Explain a skip only if it leaves a required check incomplete. State remote CI results only when they affect readiness.
- Keep intermediate commit hashes, agent history, raw logs, detailed benchmark runs and style-tool reports out of the PR body. Link detailed records instead. For a performance change, include only the measurements needed to judge its effect.
- For a sound change, list new or changed renders, what to hear and whether the files are attached or local. Otherwise, state that sound stays unchanged and link the manual checks. Do not repeat old render lists or acceptance history. State relevant unverified hardware or listening checks in one sentence.
- Use the [asd-ste100 skill](https://github.com/danyuchn/asd-ste100-skill) for every PR title, description and changelog. Apply it before publication and after each edit. Use its STE-flavored mode for PR text. Apply its structural rules and review its lexical advice. Keep technical names and the original meaning.
- Run the skill's `scripts/ste-lint.py` on the PR title and body. Review each finding. Revise the text or explain retained wording to the owner. Report the skill mode and lint result to the owner, not in the PR body. A clean lint result does not prove full ASD dictionary compliance. If the skill is unavailable, tell the owner before publication. Do not claim a review or check that you did not do.
- Use the same scopes for commits and PRs. Choose the main affected area, not a Rust crate name. Tests use the scope of the behavior they test, not `tests`. For a PR with several areas, choose the main scope and describe the other areas. Keep the atomic commit rule above.
- Do not add scope aliases. Use `input`, not `keyboard`, `keymap` or `controls`. Use `tui`, not `ui`.

| Scope | Area |
| --- | --- |
| `pads` | Pad play, copy, swap and pad parameters |
| `chop` | Chopping, cursor, slices and slice assignment |
| `files` | File browser, filter and sample loading |
| `settings` | Settings and their persistence |
| `midi` | MIDI devices, profiles and control learning |
| `input` | Keys, event routing and shared keyboard/MIDI rules |
| `tui` | Drawing, indicators, hints and layout |
| `engine` | Sound, voices, effects and audio-thread work |
| `specs` | OpenSpec requirements and artifacts only |
| `docs` | Documentation and plans |
| `build` | Build, dependencies, Taskfile, CI and development tools |

## Controller-first development

- Read `docs/PROJECT.md` and `docs/plans/README.md` before preparing the next change. The order is keymap cleanup (83a), input and visual control (84–90), SMC-PAD (91–94), then transport and patterns (95–101). Keep the owner decisions in each change's design. Ask about J/L on Pads before 83a code; proposed option A is not acceptance.
- The goal is every action without typed text from the SMC-PAD, without losing keyboard controls. The plans do not prove that goal is met. Measure the Linux device in 91 before accepting its profile.
- From 84, test each shared input scenario with keyboard events and raw MIDI through the real profile and dispatch. Controller-only holds, layers and velocity need MIDI tests, not a fake keyboard equivalent. Do not replace production routing with a test-only path.
- Refactors keep the agreed behavior and keymap. List each behavior fix in a delta with a test; do not hide a race fix inside a code move. New scope or a contradiction means stop and propose a spec edit.
- From 87, each new mode needs its visible badge, pad state and hints. From 92, each new action states its keyboard and controller paths, or its text-only exception. Change 93 checks reach from screens and modes; 93a adds comfort before transport. Pad lights (94) are optional.
- Each proposal gives separate owner checks for keyboard and controller, plus the renders to hear. Keep current capabilities, planned work and unverified hardware facts separate in documents and reports.

## Controller usability goal

This is the main product goal. It has priority over a short implementation.

- The owner does every action from the SMC-PAD without a memo. Examples: select a pad, edit it, add FX, record from the microphone or the output, chop, assign, use A1, settings, save and exit. Recording is one example, not the full scope.
- For each user scenario, check each step:
  1. What does the owner press?
  2. What does the screen show immediately after the press?
  3. Does the screen show the next step?
  4. Does the screen show how to cancel or go back?
- A step fails if the screen shows nothing, shows wrong data, or needs a memorized pad number.
- The screen shows the current state at all times, also after the owner releases PAD BANK. The state is the active mode, the item in hand, the running operation, the next step and the cancel control.
- The same action uses the same control on all screens, layers and modes. This applies to yes, cancel or back, undo, place on a pad and move through a list.
- Count the presses of each route. Make each route as short as possible.
- If a spec, the code or a plan contradicts this goal, stop. Tell the owner in Russian, in plain words, without code names. Give two or three options. For each option, tell what the owner presses and sees, what becomes better and what becomes worse. Put your recommendation first.

### Usability checks

Use three levels of checks. Select the level by the scope of the change.

1. Automatic tests run on each commit. They check the SMC-PAD exit of each mode and the words of the hints after each input device. They also check that hints fit at 80×26 and that panel labels come from the glossary.
2. A targeted walk checks only the scenarios and actions that the change touches. It takes 10–15 minutes.
3. A full walk checks all user stories and all SMC-PAD actions. It takes about one hour.

- Before the owner check of a change, estimate its scope. Tell the owner which level you recommend, why, and how long it takes. Do not start a full walk without the owner's agreement.
- A change of sound, documents or internal code only needs level 1.
- When a walk finds a problem, add an automatic test for it if possible, so that level 1 finds it next time.
- When you add or change a user scenario, a mode or an SMC-PAD action, include these checks in the same change:
  1. Add each new mode to the mode walker test in `crates/app/src/input_tests/controller_reach.rs`. The test enters every mode in several starting states, opens Help and a question over it, and checks the way back with device pad 1.
  2. Test the hints after an SMC-PAD input and after a key. Test the screen at 80×26 and at 120×40.
  3. Give a new panel label one meaning. Add it to the label glossary test.
  4. Count the presses of the new route. Add the route to the route table for keyboard and SMC-PAD.
  5. Tell the owner the scope and the recommended walk level.
- Give the owner manual checks as short arrow chains. Write `[P1]` for a pad or a button, `` `CHOP` `` for a screen or a mode and «text» for text on the screen.

## Real time — you must not break it

- In the audio callback: no memory allocation, no mutexes, no I/O, no logging, no panics.
- Communication between threads: only lock-free queues (`rtrb`) and atomics.
- A background thread decodes the samples and loads them into memory. Then the background thread sends the ready samples to the audio thread.
- Smooth every change of volume and parameters. No clicks.
- The UI and MIDI run in their own threads. A UI freeze does not stop the sound.

## Tests — the agent does not hear sound

- The engine can make an **offline render**: a scenario (pad hits, time, parameters) → WAV without a sound card.
- Automatic checks of renders: no NaN or infinities, no clipping, required silence, level, timing ±1 sample and clicks.
- Render every new effect to WAV. Check level, timing and clicks automatically.
- For fx-core amount controls, check RMS at 0 %, 50 % and 100 %, within ±1.5 dB of the reference.
  Define reference sounds and measurement windows in the design.
- Render every roll-matrix cell at 172 BPM. Check press between steps, release between steps, and press/release within one step.
  Check quantized starts, the running pattern and return without unintended gaps or doubled hits.
- For each sound feature: a WAV in `renders/` for the owner.
- Do not add third-party samples, breaks or kits to the repository.
  Tests and repository renders use generated sounds or the owner's recordings released under CC0.
- If an optional demo needs a well-known break, the owner downloads it and keeps it outside the repository.
  Only that optional demo test skips when the external file is missing.
  Required tests use the permitted audio sources and do not skip because a demo file is absent.
- Audio callback benchmark: at 32 voices (polyphony from 02), not more than 50 % of the buffer budget (128 samples / 48 kHz).
- Test the input logic (keyboard, MIDI, keyboard layouts) without hardware, on recorded event sequences.
- **Every user scenario in the specs is covered by a test.** A requirement or scenario goes into a spec — the same change adds a test that walks it: input logic on recorded events, state in a unit test, sound in an offline render with the automated checks. Name the test after the spec scenario, so the name shows which scenario is covered. What cannot be automated (how the sound feels) the owner checks in `renders/`, but even there an automated check for clipping, silence and timing is required. A step is not done until its scenarios are covered. The test `crates/app/tests/scenarios.rs` checks this in `task check`: a scenario of `openspec/specs/` with no test that names it fails the check. A scenario that you cannot test without hardware goes into `openspec/untested.md` with its reason, and only there. Archive a change only when this test passes with its scenarios in the main specs.
- **The agent runs the program live only when it is cut off from the owner's sound.** At that time the owner listens to their own sound (Bluetooth headphones). A second JACK client with a small buffer can break that sound. Config in `target/ux/cfg/ptsr/config.toml`: `[audio] backend = "jack"`, `buffer_size = 1024`. Variables `PIPEWIRE_REMOTE=ptsr-none JACK_DEFAULT_SERVER=ptsr-none` and `XDG_CONFIG_HOME`/`XDG_STATE_HOME`/`XDG_DATA_HOME` inside `target/ux`. Run it in a separate server `tmux -L ptsr-ux`. Capture the screen with `capture-pane -p`. After the first start, check: the log has `JACK unavailable` and has no `JACK: active`, and `pw-cli ls Node | grep ptsr` is empty. This does not cut off MIDI: the run reads the owner's controller. This does not let you check sound (Space, cursor, the cut by ear). The owner checks it.

## Keyboard and controllers

- The left half of the keyboard is **only pads**: physical keys `1 2 3 4 / Q W E R / A S D F / Z X C V`, in any layout (including Russian), with a key release event. Shift on pads = full hit velocity.
- The only exception is an open text input line (filter, name). While it is open, all keys type text and the pads are silent. The line opens explicitly (`/`) and closes with Enter or Esc.
- Commands are only on the right half, arrows, F keys, Space, Enter, Esc, Tab, Backspace and Ctrl/Alt+letter. **Never** assign commands to the keys of the pad block. This rule also applies to these keys with Shift. Shift on pads is only hit velocity. With arrows and other command keys, Ctrl, Alt and Shift are modifiers (Shift is a fine step).
- The program thinks in **logical actions** (`chop.cut`, `slice.fade`, `pad.trigger`), not in the buttons of a specific device. Profiles in `config/devices/*.toml` and `config/keymap.toml` decide what each button does.
- Several MIDI devices work at the same time. One setting in F12 (MIDI tab) decides how absolute knobs and faders catch a value: `jump` (default, the parameter goes to the knob position at once), `pickup` (waits until the knob reaches the value) or `scale` (catches up toward the end stop). Takeover is counted separately for each device and knob. A value jump is smoothed without a click.
- At the bottom of each screen: help by groups, with the current states of the toggles. F1 shows the full help.

## Stack

Rust stable. Sound: `jack` through PipeWire-JACK (fallback: `cpal`). MIDI: `midir`. UI: `ratatui` + `crossterm` with the kitty keyboard protocol. Decoding: `symphonia`. Transients: `aubio`. Configs: `serde` + TOML. Queues: `rtrb`.

## License and dependencies

- The project is under GPL-3.0-or-later. For each new dependency, check that its license is compatible.
- `cargo deny check licenses` checks every dependency in `task check`, including build and dev dependencies.
- A new license in `deny.toml` needs the owner's approval. Do not add an exception to bypass this rule.
- GPL-2.0-only is not compatible with the project's license. Do not add a dependency under GPL-2.0-only.
- Do not add heavy dependencies without a reason. Name the reason in the proposal.

## What not to do

- Do not implement what is not in the active change, even if VISION.md has it.
- Do not change the format of project files and configs without a migration and without a change.
- Do not say "done" if you did not run the tests and did not put the renders in place.
