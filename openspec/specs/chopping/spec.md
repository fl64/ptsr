# chopping Specification

## Purpose
Cutting a sample into slices on the chop screen (F3) and laying the slices out on pads, from the keyboard and from controllers, without changing the source file.

## Requirements

### Requirement: Chop screen
Chop SHALL open the selected pad's sample and show its wave, cuts, selected slice and cursor.
Only owner actions (cursor keys, snap, slice selection) SHALL move the cursor.
It SHALL appear as `!` above the wave, with its time on the slice line.
Playback and cursor edits SHALL use it.
A thin playhead SHALL run while the sample plays and disappear when it stops, without moving the cursor.

#### Scenario: Open from a pad
- **WHEN** the selected pad has a sample and the owner presses F3
- **THEN** the chop screen shows the waveform of this sample, drawn with Braille characters

#### Scenario: Empty pad
- **WHEN** the selected pad has no sample and the owner presses F3
- **THEN** the screen does not change, the status says "pad is empty"

#### Scenario: The cursor is visible
- **WHEN** the chop screen is open
- **THEN** the `!` marks the cursor above the wave and the slice line names its time in the sample

#### Scenario: The playhead does not take the cursor
- **WHEN** the cursor stands at 1.0 s and the owner presses play and lets it run to 3.0 s
- **THEN** a thin line runs from 1.0 s to 3.0 s, the `!` and the slice line stay at 1.0 s

### Requirement: Equal-parts auto-chop
The system SHALL chop a sample into equal parts (2, 4, 8, 16, 32); one command switches to the next count. When cuts made by hand would go, the command SHALL ask first, with P4 yes and P1 no. Cuts made by the program SHALL be replaced without a question.

#### Scenario: Eight parts
- **WHEN** the owner presses the auto-chop command until the count is 8
- **THEN** the sample has 7 markers at equal distances, the header says "8 slices"

#### Scenario: Equal parts over hand cuts asks
- **WHEN** the owner made a cut by hand and presses the equal-parts command and answers no
- **THEN** the cuts stay as they were

### Requirement: Chopping in time

Cut here and the M key SHALL cut at the stationary edit cursor during playback and while stopped. The moving playhead SHALL NOT select the cut position. A cut SHALL preserve the edit cursor and keep active preview playback running. Cell availability SHALL use the same edit cursor and cut limits as the action.

#### Scenario: Cut while playing
- **WHEN** preview playback runs past the stationary edit cursor and the player presses Cut here or M
- **THEN** the new cut appears at the edit cursor
- **AND** the cursor stays in place and playback continues

#### Scenario: Cut availability follows the stationary cursor
- **WHEN** playback passes a valid cut position but the edit cursor stands on an existing cut or the sample boundary
- **THEN** Cut here stays inactive
- **AND** a press changes no cut and playback continues

### Requirement: Slice editing
The system SHALL support cursor movement, fine taps and accelerated holds to move the selected slice's start, cut deletion and undo without a mouse.
A cursor exactly on a cut SHALL select the slice to its right.
The slice under the cursor SHALL play when the cursor stops on it and stay selected while the cursor moves within it.

#### Scenario: The cursor selects
- **WHEN** the owner presses → and the cursor enters the next slice
- **THEN** that slice becomes selected and highlighted, and plays once

#### Scenario: Select a slice
- **WHEN** the owner presses the "next slice" action (from a controller)
- **THEN** the next slice is selected, highlighted on the waveform and plays once

#### Scenario: Coarse move
- **WHEN** the owner holds the key that moves the start of the selected slice
- **THEN** the first repeat moves the cut by 1/128 of the visible wave, the step grows over
  6 repeats to 1/32 per repeat and stays there: about a screen in 1.3 s at the system's 25
  repeats a second, at any zoom

#### Scenario: Fine adjustment
- **WHEN** the owner taps the key that moves the start of the selected slice
- **THEN** the cut moves by 1/128 of the visible wave, about one cell of the screen; a tap is
  the fine step, holding speeds up

#### Scenario: Trim the sample start
- **WHEN** the first slice is selected and the owner moves its start to the right
- **THEN** the sample starts later, the silence before the first hit is not played; the file does not change

### Requirement: Delete a slice bound

`Backspace` and `Ctrl+Backspace` SHALL delete the selected slice's start cut, and `Alt+Backspace` its end cut.
These SHALL match the bounds lit by held `Ctrl` and `Alt`.
A region edge SHALL NOT be deleted.
When the cursor is exactly on a cut, `Backspace` SHALL delete that cut.

#### Scenario: Undo a delete
- **WHEN** the owner deletes the cut at the start of a slice and then presses undo
- **THEN** the cut is back at its old position

#### Scenario: Delete the lit bound
- **WHEN** slice 3 is selected and the owner holds Alt (its end lights) and presses Backspace
- **THEN** the cut between slices 3 and 4 is gone, slices 3 and 4 are one slice, and undo brings the cut back

#### Scenario: The cursor on a cut
- **WHEN** the snap is `cuts`, the owner moves the cursor onto a cut with `L` (or with the
  "next cut" action of a controller) and presses Backspace
- **THEN** that cut is gone, and the slices on both sides of it are one slice

### Requirement: Slice boundaries from knobs
The system SHALL let a knob set the start and another knob the end of the selected slice, inside the space between the neighbouring cuts, with soft takeover for absolute knobs.

#### Scenario: Turn the start
- **WHEN** slice 3 is selected and the owner turns the "slice start" knob
- **THEN** the cut between slices 2 and 3 follows the knob, from just after the start of slice 2 to just before the end of slice 3

#### Scenario: Another slice selected
- **WHEN** the owner selects another slice and turns the knob from a position far from the new cut
- **THEN** the cut does not jump; it starts to follow once the knob reaches its position, and the status says which way to turn

### Requirement: Listen mode

In Chop listen mode, bank actions SHALL change banks. Until a slice of this file lies on a pad, the grid SHALL act as a slice keyboard outside pattern work. Key k SHALL play and select slice 16·b + k, where b is the selected bank. The row SHALL name the slice range and cells SHALL draw slice waves. An active recording phase SHALL instead show and play real pads of the chosen bank.

#### Scenario: Before the layout
- **GIVEN** a sample has 8 slices, none lies on a pad and no pattern work is active
- **WHEN** the owner hits the third pad key on Chop
- **THEN** slice 3 plays and is selected, the grid names the cells `slice 1`…`slice 8`, and the row over it says `slices 1–8`

#### Scenario: Record real pads while an unassigned chop is open
- **WHEN** an unassigned chop is open and pattern count-in or recording becomes active
- **THEN** the grid names real pads and pad input plays those assignments, not an unassigned slice preview
- **AND** only accepted recording-phase hits enter A1 and ending pattern work restores the slice keyboard

### Requirement: Listen with assigned slices

With slices of this file on pads, Chop listen SHALL show and play the current bank's real pads as Pads does.
A pad holding a slice of this file SHALL name it (`slice 3`), and other pads SHALL be dimmed.
If the current bank has none, Chop SHALL open on a bank holding them.
Unassigned slices SHALL remain audible through cursor arrows and jumps by cuts.

#### Scenario: Check a slice
- **WHEN** slices 1–8 of a break lie on pads 1–8 of bank 2, bank 1 is shown, the owner opens the break on the chop screen from the files screen and hits the third pad key
- **THEN** the grid shows bank 2, the third pad plays slice 3 from its start to its end without a click, and the dimmed pads of bank 2 play what they hold

### Requirement: Assign mode
On the "assign" command, the system SHALL show the real pads of the current bank with what lies on them, let the owner change banks, and show which slice goes to which pad and which pads it replaces. By hand, each pad hit SHALL put the selected slice on that pad at once. All in order, the owner hits a start pad, and an application that would overwrite pads SHALL ask first and show what lies there. Leaving the mode SHALL keep the placed slices and SHALL drop an order plan that is not applied.

#### Scenario: See what is taken
- **WHEN** the owner enters the assign mode
- **THEN** each pad of the bank shows its sample name or that it is empty, the planned pads show the slice number, the pads that would be replaced are highlighted, and a summary says how many slices go to which banks and how many pads are replaced

#### Scenario: By hand
- **WHEN** the owner selects slice 1 and hits pad 1, then hits pad 2
- **THEN** slice 1 is on pad 1 and slice 2 is on pad 2 at once (the selection moved on after the first hit); other slices are not placed

#### Scenario: Start the chain on another pad
- **WHEN** the owner switches to "all in order", turns to bank 3 and hits pad 5
- **THEN** slice 1 is planned on pad 5 of bank 3 and the rest follow from there; nothing is planned before a start pad is hit

#### Scenario: Nine slices
- **WHEN** a break is cut into 9 slices, the plan is all in order from pad 1 of an empty bank 3 and the owner applies it
- **THEN** the slices go to pads 1–9 of bank 3 at once, pads 10–16 are not touched, the status says "slices placed on bank 3"

#### Scenario: More slices than pads to the end of the bank
- **WHEN** 9 slices are applied in order starting from pad 13 of bank 1
- **THEN** slices 1–4 go to pads 13–16 of bank 1, slices 5–9 to pads 1–5 of bank 2, the status says "slices placed on banks 1–2"

#### Scenario: Overwrite only after a question
- **WHEN** the plan covers pads Q and W of bank 2 that hold "kick" and "amen 3" and the owner applies it
- **THEN** nothing changes yet; a question shows which pads would be overwritten and what lies on them ("bank 2, pad Q: kick → slice 1", "bank 2, pad W: amen 3 → slice 2"); confirming places the slices, declining leaves the pads and the plan as they were

#### Scenario: Out of pads
- **WHEN** the slices do not fit before the end of bank 8
- **THEN** the extra slices are not assigned, the summary and the status say how many slices did not fit

#### Scenario: Hear the plan
- **WHEN** the owner hits a pad in the assign mode
- **THEN** the slice that the hit puts or plans on that pad plays

#### Scenario: Leave without changes
- **WHEN** the owner leaves the assign mode all in order before the start pad hit
- **THEN** no pad changes

#### Scenario: Slice playing on a pad is replaced
- **WHEN** a pad plays a slice and a plan with another slice for this pad is applied
- **THEN** the playing sound continues or stops with a fade, without a click; the next hit plays the new slice

### Requirement: Slices in the session
The system SHALL save slices in the session and restore them at start; sessions from earlier versions SHALL open with whole-file pads.

#### Scenario: Restart
- **WHEN** slices are on pads and the program is restarted
- **THEN** each pad plays the same slice as before and is named after it, e.g. "break 5"

#### Scenario: Old session
- **WHEN** the session file was saved before slices existed
- **THEN** it opens, every pad plays its whole file as before

### Requirement: Chop actions are learnable
The system SHALL list all chop screen actions, including the slice start and end knobs and the assign mode commands, in MIDI learn under their own group, so any controller control can perform them.

#### Scenario: Learn the cut
- **WHEN** the owner opens MIDI learn and selects "chop.cut" in the CHOP group
- **THEN** the next pressed controller button performs the cut on the chop screen

### Requirement: Linked slices
The system SHALL keep the cuts of a file, also when none of its slices lies on a pad, and SHALL keep the pads with its slices linked to them, so a change of a cut changes these pads at once. A new cut inside a slice that lies on pads keeps these pads on the left part, the slice that still starts at their cut; the right part is a new slice on no pad.

#### Scenario: Fix a slice after the layout
- **WHEN** slices 1–8 of a break are on pads 1–8 and the owner opens pad 3 with F3 and moves the start of slice 3 by 20 ms to the right
- **THEN** pad 2 plays 20 ms longer and pad 3 starts 20 ms later, without laying the slices out again

#### Scenario: Open the whole break from a slice
- **WHEN** the owner selects a pad with slice 5 of a break and presses F3
- **THEN** the chop screen shows the whole break with all its cuts and slice 5 selected

#### Scenario: Join two slices
- **WHEN** pads 2 and 3 hold slices 2 and 3 and the owner joins slice 3 with slice 2
- **THEN** pads 2 and 3 both play the joined slice, and the pads with later slices keep playing the same sound under numbers one lower

#### Scenario: Chop again into equal parts
- **WHEN** pads hold slices of a break and the owner replaces its cuts with equal parts
- **THEN** these pads keep playing what they played and are no longer linked, the status says how many pads were unlinked

#### Scenario: Undo the new chop
- **WHEN** the owner has replaced the cuts with equal parts and presses undo
- **THEN** the old cuts are back and the pads are linked to them again

#### Scenario: Cut inside a slice on a pad
- **WHEN** slice 1 of a break lies on pad Q and the owner cuts inside slice 1
- **THEN** Q plays slice 1 from its start to the new cut and stays linked, the status says "pad 1-Q is shorter now; Ctrl+Z returns"; the right part is slice 2 on no pad; pads with later slices stay linked under numbers one higher

#### Scenario: The status says the pads changed
- **WHEN** slices are on pads and the owner moves, deletes or adds a cut or a region edge that bounds them
- **THEN** the status says how many pads changed and that Ctrl+Z returns them; after undo it says how many pads changed back

#### Scenario: Undo the cut
- **WHEN** the owner undoes the cut inside slice 1 of pad Q
- **THEN** the cut is gone and Q is linked to slice 1 again

#### Scenario: Restart
- **WHEN** the program is restarted
- **THEN** the cuts of each chopped file and the links of its pads are restored

#### Scenario: Chopped, nothing laid out
- **WHEN** the owner cuts a sample, puts no slice on a pad and restarts the program
- **THEN** the chop screen of that sample shows the same cuts

### Requirement: Chop from the files screen
The system SHALL open the selected file of the files screen on the chop screen without putting it on a pad first.

#### Scenario: Chop a found break
- **WHEN** the owner selects a file on the files screen and presses F3
- **THEN** the chop screen opens with this file, no pad changes until a plan is applied

### Requirement: Play from the selected slice
The system SHALL start playback on the chop screen from the cursor, every time, as the play mode says (see "Play modes"); stopping does not move the cursor, so the next play starts from the same place.

#### Scenario: Listen from the middle
- **WHEN** the cursor stands at slice 5 and the owner presses play
- **THEN** playback starts there and goes on to the end of the region, or of the sample when no region is set

#### Scenario: The cursor survives a pause
- **WHEN** the owner stops the playback
- **THEN** the cursor stays where the owner put it and the next play starts from it again

### Requirement: Pad hit selects the slice
The system SHALL, in the listen mode, make the slice of this file played by a pad hit the selected slice, so the next edit acts on it; a hit on a pad that plays no slice of this file selects nothing.

#### Scenario: Fix the slice just heard
- **WHEN** slice 6 lies on pad 6 of the bank shown and the owner hits it and then moves the slice start
- **THEN** slice 6 is selected and highlighted, and its start moves

### Requirement: Assign slice by slice
The system SHALL open the assign mode by hand with the slice selected before it opened. Each pad hit SHALL put the selected slice on that pad at once and play it. Then the selection SHALL move to the next slice that is not on a pad yet. When all slices are on pads, the selection SHALL stay, and a hit SHALL put the selected slice on one more pad.

#### Scenario: Tap pads in turn
- **WHEN** a chop has 4 slices with slice 1 selected, and the owner presses P and hits pads Q, 1, W, E
- **THEN** after each hit, the next slice lies on its pad: 1 on Q, 2 on 1, 3 on W, 4 on E
- **AND** the status says that all 4 slices are on pads

#### Scenario: Assign the slice just heard
- **WHEN** the owner hits the fifth pad key in the listen mode, presses P and hits pad Q
- **THEN** slice 5 lies on Q at once and no other pad changed

#### Scenario: All placed
- **WHEN** all slices are on pads with slice 4 selected, and the owner hits another pad
- **THEN** slice 4 also lies on that pad and plays

#### Scenario: Undo a tap
- **WHEN** the owner undoes the last tap
- **THEN** that pad gets back what lay on it before, with its trim, and the selection goes back to that slice

### Requirement: Ask before overwriting pads
The system SHALL, before any step that loses what lies on a pad and cannot be undone, show in plain words which pads lose what and what takes its place, and SHALL do the step only after the owner confirms; declining changes nothing. A step that replaces cuts made by hand SHALL ask too, and its question SHALL name the undo.

#### Scenario: Apply a plan over taken pads
- **WHEN** a plan puts slices 1 and 2 on pads Q and W of bank 2 that hold "kick" and "amen 3" and the owner applies it
- **THEN** a question lists "bank 2, pad Q: kick → slice 1" and "bank 2, pad W: amen 3 → slice 2", says that the files on disk stay, and offers Enter to replace and Esc to keep

#### Scenario: Put a file on a taken pad
- **WHEN** a file is in hand on the files screen and the owner hits a pad that holds "kick"
- **THEN** a question says that "kick" on that pad will be replaced by the file; Esc keeps "kick" and the file stays in hand

#### Scenario: Steps that can be undone
- **WHEN** a step can be taken back with undo and removes no cut made by hand (cuts by the program, the plan itself)
- **THEN** it is done without a question

#### Scenario: Same sound again
- **WHEN** the owner puts on a pad the same whole file that the pad already plays
- **THEN** no question appears and the pad does not change

### Requirement: Chop screen readability
The system SHALL show on the chop screen, without cutting text: the plan summary in full, the selected slice both on the waveform and, while the pads are shown, on the grid of the listen mode, empty pads in the assign mode as only "empty", and in the overwrite question each pad as "bank B, pad K: what → new".

#### Scenario: Selected slice on the grid
- **WHEN** the pads are shown and the owner hits pad W in the listen mode
- **THEN** pad W is highlighted as selected on the grid

#### Scenario: Selected slice with the pads hidden
- **WHEN** the pads are hidden and the owner hits pad W in the listen mode
- **THEN** the pad line names pad W and its slice, and the slice is selected on the waveform

#### Scenario: Plain overwrite question
- **WHEN** the plan puts slice 3 on pad 3 of bank 1 that holds "kick" and the owner applies it
- **THEN** the question says "bank 1, pad 3: kick → slice 3"

#### Scenario: One slice in plain words
- **WHEN** a file is not cut yet and the chop screen is open
- **THEN** the header says "1 slice", not "1 slices"

#### Scenario: Labeled slice line
- **WHEN** the owner selects a slice on the chop screen
- **THEN** its line names the slice, start and length with their units

### Requirement: Equal parts go on after a restart
The system SHALL step equal parts on from the current number of slices when it is one of 2, 4, 8, 16, 32, also for a chop restored from the session.

#### Scenario: Eight slices after a restart
- **WHEN** a sample was cut into 8 equal parts, the program was restarted and the owner presses the equal-parts command
- **THEN** the sample is cut into 16 parts

### Requirement: Zoom around the cursor
The system SHALL let the owner zoom the wave view twice in or out around the zoom anchor. The view SHALL follow the cursor when the cursor moves. The view SHALL keep at least 256 frames and SHALL NOT be wider than the sample. The wave, numbers and dimming SHALL draw from the view.

#### Scenario: Zoom in and out
- **WHEN** the owner presses zoom-in twice and then zoom-out
- **THEN** the wave is a quarter of its full width and then back at the half of it; the cursor stays at the same place of the picture

#### Scenario: The view follows
- **WHEN** the cursor walks off the edge of the view
- **THEN** the view shifts so the cursor is visible again

### Requirement: Chop region
The system SHALL let the owner set the start and the end of the playable region from the cursor with the region actions and clear it back to the whole sample; equal parts and playback cover only the region; the region is at least one frame long.

#### Scenario: Region from I to O
- **WHEN** the owner presses `,` at frame 30_000 and `.` at frame 60_000 and then runs equal parts
- **THEN** the parts cover the region from 30_000 to 60_000, and the outside is dimmed

#### Scenario: A region keeps pads linked to the slices inside it
- **WHEN** 16 slices of a break are on pads and the owner presses `,` in the middle of the break
- **THEN** the pads with slices inside the region keep following their slices; the pads whose cuts fell outside play the slice that now covers that place, as after a delete

#### Scenario: Play the region
- **WHEN** the region is set and the owner presses play
- **THEN** the sound stops at the region end, not at the end of the file

#### Scenario: Clear and undo
- **WHEN** the owner presses `Ctrl+,` to clear the region
- **THEN** the region is the whole sample again and undo restores the previous region

### Requirement: Cursor modes
`J` `L` (← →) SHALL move the cursor within the region.
In even steps, a tap SHALL move 1/128 of the visible window, at least one frame.
Holding SHALL accelerate over 6 repeats to 1/32 of the window per repeat.
Slice bounds SHALL use the same steps at every zoom.
Zooming in SHALL give finer steps because steps follow the view.

#### Scenario: Steps follow the view
- **WHEN** the view shows the whole file and the owner presses →
- **THEN** the cursor moves by 1/128 of the file; after zooming in the same press moves it by 1/128 of the smaller view

#### Scenario: Even steps on a break
- **WHEN** the chop screen opens on a break of decaying hits and the owner presses → twelve times
- **THEN** the cursor moves twelve even steps, a peak does not hold it back

### Requirement: Cursor hit jumps

In hits mode, the cursor SHALL jump to the next or previous strong hit's start when that hit is on screen.
Without a strong hit ahead on screen, it SHALL move in even steps.
A strong hit SHALL use the shared threshold in "One rule for the hits".

#### Scenario: Hit to hit
- **WHEN** hits mode is on and the owner presses → and then ←
- **THEN** the cursor lands on the start of the next hit and then back on the start of the previous one

#### Scenario: No hits on the screen
- **WHEN** hits mode is on and no hit lies ahead of the cursor on the screen
- **THEN** → moves the cursor in even steps until a hit comes into view, and then jumps to it

### Requirement: Cursor cut jumps

In cuts mode, the cursor SHALL jump right to the next cut, or the region end when none remains.
It SHALL jump left to the previous cut, or the region start.
The slice under the cursor SHALL be selected and play, and the page SHALL follow it.

#### Scenario: Cut to cut
- **WHEN** cuts mode is on, the cursor stands inside slice 2 of 4 and the owner presses `L` twice and then `J`
- **THEN** the cursor lands on the start of slice 3, then of slice 4, then back on the start of slice 3, and each slice plays

#### Scenario: To the ends
- **WHEN** cuts mode is on, the cursor stands in the last slice and the owner presses `L`
- **THEN** the cursor lands on the end of the region; in the first slice `J` lands on its start

### Requirement: Cursor snap selection

Chop SHALL open in even steps.
`N` SHALL cycle even steps, hit to hit and cut to cut, with the mode visible in the help line.
The cut command SHALL cut at the cursor also on pause.

#### Scenario: N walks the three modes
- **WHEN** the chop screen opens and the owner presses `N` three times
- **THEN** the help line says `snap: hits`, then `snap: cuts`, then `snap: off`

#### Scenario: Fine step
- **WHEN** the owner zooms in four times with `I` and presses `L`
- **THEN** the cursor moves by 1/128 of the smaller view, a sixteenth of the step on the
  whole file

#### Scenario: Cut on pause
- **WHEN** the playback is stopped and the owner presses the cut command
- **THEN** a cut appears at the cursor, as it does while playing

#### Scenario: Small rises are passed
- **WHEN** hits mode is on and between two hits of a break a sustained sound swells by a few dB
- **THEN** → goes from the first hit to the second, the swell does not stop the cursor

### Requirement: Held keys repeat on the chop screen
The system SHALL repeat the cursor arrows, the cut nudge and zoom while their key is held; pads and the other commands act once per press.

#### Scenario: Hold the arrow
- **WHEN** the owner holds → on the chop screen
- **THEN** the cursor keeps moving until the key is released

#### Scenario: A held pad does not roll
- **WHEN** the owner holds a pad key
- **THEN** the pad plays once

### Requirement: Open on your slice
The system SHALL open the chop screen from a pad that plays a part of the file with the
view on that part: the part in the middle, half of its length shown on each side, and the
slice where the part starts selected. This holds for a pad that follows the cuts of the
chop and for a pad that plays its own piece (its start or end moved by hand, or its
source set to the pad). From a pad that plays the whole file the view is left as it was. The zoom out
shows the whole file again.

#### Scenario: Open on your slice
- **WHEN** slice 5 of a break lies on pad 2-Q and the owner presses F3 on it
- **THEN** the view shows slice 5 in its middle with half of it on each side, slice 5 is selected, and zooming out reaches the whole file

#### Scenario: Open on your own piece
- **WHEN** pad 7 played slice 3 of a break, the owner moved its start 2 ms later on the
  SOURCE page, closed the edit and presses F3 on it
- **THEN** the view shows the piece of pad 7 in its middle with half of it on each side,
  slice 3 (where the piece starts) is selected, and the chop keeps its cuts

### Requirement: The source is marked
The system SHALL mark on the chop screen where the whole file lies: the bank row puts `◆` at every bank that holds a pad playing this file whole, and on the grid such a pad says `◆ all` and is not dimmed.

#### Scenario: The source is marked
- **WHEN** pad 1-1 plays the whole break, its slices lie on bank 2 and the owner opens the chop screen from pad 2-Q
- **THEN** the bank row shows `◆` at bank 1; after `Ctrl+1` pad 1-1 says `◆ all` and is not dimmed

### Requirement: The chop wave is colored by frequency
Chop SHALL colour each selected-slice wave column by the band most above its own file average: low red, mid green, high blue.
That band SHALL contribute most of the colour.
Other slices within the region SHALL be grey at the same brightness, and the wave outside SHALL be dim.
Picture mode SHALL use the same colours.
Other screens' strips and pad waves SHALL remain uncoloured.

#### Scenario: Kick and hat by color
- **WHEN** a break with a kick and a hat is open on the chop screen and the slice with them is selected
- **THEN** the columns of the kick are red and the columns of the hat are blue, also when the three bands of the break are nearly even on average

#### Scenario: The selection stays visible
- **WHEN** slice 3 is selected
- **THEN** the wave of slice 3 is in color and the other slices are grey, with no background plate

### Requirement: The source pad stands apart
The system SHALL draw, on the chop screen, the frame of a pad that plays the whole file of
the open chop dashed (`┄` `┆`), in the colour a frame of that pad has anyway; the pads of
slices and the other pads keep solid frames. The wave and the `◆ all` note stay.

#### Scenario: The whole file among its slices
- **WHEN** pad 1-1 plays the whole break, pads 1-2…1-8 play its slices and the chop screen shows bank 1
- **THEN** pad 1-1 has a dashed frame and pads 1-2…1-8 solid ones

#### Scenario: Another file
- **WHEN** a pad of the bank plays the whole of another file
- **THEN** its frame stays solid

### Requirement: Graphic waveform
The system SHALL draw the waveforms with Braille characters by default and SHALL draw them with kitty graphics when the owner switches the picture on in the settings (F12) and the terminal supports it: the chop screen waveform. The switch is kept in the config and takes effect at the next start.

#### Scenario: Braille by default
- **WHEN** the owner starts the program in a terminal with graphics and has not switched the picture on
- **THEN** the waveforms are drawn with Braille characters

#### Scenario: The picture switched on
- **WHEN** the owner sets "Wave" to "picture" on F12 and starts the program again in a terminal with graphics
- **THEN** the waveforms are drawn as pictures

#### Scenario: The picture does not blink
- **WHEN** the owner moves the cursor across slice bounds on a terminal with graphics
- **THEN** the wave stays on the screen the whole time: a changed picture appears over the old one before the old one is taken off

#### Scenario: Terminal without graphics
- **WHEN** the terminal does not support kitty graphics
- **THEN** the waveforms are drawn with Braille characters, all functions are available

> The X-Session chop profile moved to 21-edit-mode (the parameter standard); it lands
> after the key roles and the edit pages are in place.

### Requirement: Auto-chop by hits

H SHALL cut at hit starts using a threshold below the loudest hit.
Each press SHALL cycle -6, -12, -18, -24, -30 dB, then -6 again.
`chop.threshold` SHALL set a continuous threshold and recut immediately.
H and Shift+H SHALL replace cuts with equal-parts pad-link safeguards and make one undo step when cuts or threshold change.
When cuts made by hand would go, H, Shift+H and the threshold knob SHALL ask first and SHALL change no cut before yes.
The status SHALL name threshold and slice count.

#### Scenario: Break by hits
- **WHEN** a break is on Chop and the owner presses H
- **THEN** cuts land on the starts of the loud hits, and the status says how many

#### Scenario: More presses, more cuts
- **WHEN** the owner presses H again
- **THEN** quieter hits get cuts too; Ctrl+Z brings back the cuts of the press before

#### Scenario: The threshold on a knob
- **WHEN** the owner turns the knob bound to `chop.threshold`
- **THEN** cuts are added or removed at once as the threshold moves

#### Scenario: By hits over hand cuts asks
- **WHEN** the owner made a cut by hand and presses H
- **THEN** a question asks before the cuts change, and no asks keeps the hand cut

### Requirement: Reverse hit threshold

Shift+H (`chop.hits_back`) SHALL select the next higher listed threshold, stopping at -6 dB without wrapping.
Before a threshold is set, it SHALL start at -6 dB.
For a continuous value below -6 dB, it SHALL select the next higher listed value.
A value at or above -6 dB SHALL stay unchanged, so reverse never adds quieter hits.
A clamped press SHALL change nothing and add no undo step.

#### Scenario: Reverse the hit threshold
- **WHEN** the hit threshold is -18 dB and the owner presses Shift+H
- **THEN** the threshold becomes -12 dB and quieter cuts disappear
- **AND** one Ctrl+Z restores the previous cuts and -18 dB threshold

#### Scenario: Reverse hit threshold stops at the first step
- **WHEN** the threshold is -6 dB and the owner presses Shift+H again
- **THEN** cuts and threshold stay, no undo step is added, and the flash names -6 dB

#### Scenario: Reverse a continuous hit threshold
- **WHEN** the threshold knob has set -15 dB and the owner presses Shift+H
- **THEN** the threshold becomes -12 dB and the cuts follow the same hit rule

#### Scenario: Reverse keeps a higher knob threshold
- **WHEN** the threshold knob has set -3 dB and the owner presses Shift+H
- **THEN** the threshold and cuts stay and no undo step is added

#### Scenario: First reverse hit command
- **WHEN** no hit threshold has been explicitly set and the owner presses Shift+H
- **THEN** the threshold becomes -6 dB, hit cuts are made and the status names the threshold

### Requirement: Snap to hits

With hit snapping active, Cut here and M SHALL place a cut at the nearest hit within 90 ms of the stationary edit cursor. The moving playhead SHALL NOT select that hit. With hit snapping inactive, the cut SHALL use the edit cursor position.

#### Scenario: Cut slightly off the hit
- **WHEN** preview plays, hit snapping is active, and the edit cursor stands 40 ms after a hit
- **THEN** Cut here or M places the cut on that hit and reports "marker snapped to hit"
- **AND** with hit snapping inactive, the cut uses the edit cursor without a snap notice

### Requirement: Where a slice lies
The system SHALL name on the slice line of the chop screen the pads that hold the selected slice, as bank and key joined by a dash (`2-4`, `2-Q`) like the labels at the slice numbers (27), also when the slice is too narrow for its label.

#### Scenario: Two pads hold the slice
- **WHEN** slice 3 lies on pad Q of the current bank and pad W of bank 2 and the owner selects slice 3
- **THEN** the slice line says "on 1-Q, 2-W"

### Requirement: Chop knobs
Learned Chop knobs SHALL use the configured response for absolute values:
- `chop.cursor_pos`: cursor within the region.
- `chop.zoom`: visible span from region to whole file, logarithmically around the zoom anchor.
- `chop.region_start_pos` / `chop.region_end_pos`: region edges, at least 10 ms apart.
MIDI learn SHALL list these under CHOP.
The X-Session Pro profile SHALL bind `chop.zoom` to k12.

#### Scenario: Zoom knob
- **WHEN** the owner turns the zoom knob
- **THEN** the view spans from the whole file to close-ups smoothly; with the response
  `pickup` grabbing the knob from another position does not jump the view, with `jump`
  the view goes to the knob position at once

#### Scenario: Region knobs
- **WHEN** the owner turns the learned region knobs
- **THEN** the edges follow as the knob response says, and the region never gets shorter
  than 10 ms

#### Scenario: Cursor knob
- **WHEN** the owner turns the learned cursor knob
- **THEN** the cursor moves inside the region, the slice under it is selected

### Requirement: Learned cursor buttons

`chop.cursor_left` / `chop.cursor_right` SHALL step the cursor as `J` `L` do.
MIDI learn SHALL list both under CHOP.

#### Scenario: Cursor buttons
- **WHEN** the owner presses the learned "cursor right" button
- **THEN** the cursor moves one step right, as with `L`

### Requirement: Normalize

Ctrl+G on Chop and `norm` in the slice edit SHALL set one sound gain on all loaded pads of the sample. The loudest peak of the sample, or of its Chop region, SHALL sit at -1 dB. A slice placed later SHALL take the shared gain of its sample. The sound gain SHALL be separate from the pad volume and its range. The gain SHALL be at most +30 dB. The status SHALL show the gain and say when the limit stopped it. The file on disk SHALL NOT change.

#### Scenario: Quiet break
- **WHEN** the sample peaks 6 dB below full scale and the owner presses `norm`
- **THEN** each pad of the sample has the sound gain +5 dB and the status shows "+5 dB"
- **AND** the pad volume stays, and the pad plays without clipping

#### Scenario: Very quiet break
- **WHEN** the sample peaks 20 dB below full scale and the owner presses `norm`
- **THEN** the pad sound gain is +19 dB, beyond the +6 dB pad volume limit

#### Scenario: Twice in a row
- **WHEN** the owner presses `norm` a second time
- **THEN** gain is measured again from the sound, so the level does not climb twice

#### Scenario: Chop without a pad
- **WHEN** Chop was opened from Files, no pad plays the selected slice and the owner presses Ctrl+G
- **THEN** the status says there is no pad to normalize

#### Scenario: Normalize keeps the slice levels
- **WHEN** two slices of one sample are on pads, the kick slice peaks at -6 dB and the hi-hat slice at -12 dB
- **AND** the owner presses `norm`
- **THEN** both pads have the sound gain +5 dB, so the hi-hat stays 6 dB quieter than the kick

#### Scenario: A later slice takes the gain
- **WHEN** the pads of a sample share the gain +5 dB and the owner puts one more slice of that sample on an empty pad
- **THEN** the new pad has the sound gain +5 dB

### Requirement: Normalize is saved and can be undone

The sound gain SHALL be saved per pad in the project. Undo on Pads SHALL bring back the old gain. Undo on Chop or in the slice edit, as the next step after `norm`, SHALL also bring back the old gain. It SHALL say «undo: level of pad N back». One undo SHALL remove the step from both places. When no pad plays the selected slice, `norm` SHALL be grey and a press SHALL say «put the slice on a pad first».

#### Scenario: Normalize can be undone
- **WHEN** the owner presses `norm` and then undo
- **THEN** the pad sound gain returns to its value before the press

#### Scenario: Undo in the slice edit brings the level back
- **WHEN** the owner presses `norm` in the slice edit and then undo there
- **THEN** the pad sound gain returns to its value before the press and a notice says «undo: level of pad 1 back»
- **AND** a later undo on Pads does not undo the same step again

#### Scenario: Normalize without a pad is grey
- **WHEN** no pad plays the selected slice and the owner holds PAD BANK in the slice edit
- **THEN** `norm` is grey and a press says «put the slice on a pad first»

#### Scenario: The sound gain is saved
- **WHEN** a pad has a sound gain of +5 dB and the owner saves and opens the project again
- **THEN** the pad sound gain is +5 dB, and a project without the gain opens with 0 dB

### Requirement: Slice edit mode
The system SHALL open the edit mode of the selected slice with `Enter` on the chop screen
in the listen mode and close it with `Enter` or `Esc`; in the assign mode `Enter` stays
commit. The page is BOUNDS (slice start, slice end). `I` `K` pick the bound and `J` `L`
move it, the same keys as on the pads screen; a pad hit still sounds and selects the slice
it plays.

#### Scenario: Enter opens on the selected slice
- **WHEN** a slice is selected in the listen mode and the owner presses `Enter`
- **THEN** the screen names the BOUNDS page and shows what the knobs turn now

#### Scenario: Commit is untouched
- **WHEN** the assign mode is on and the owner presses `Enter`
- **THEN** the plan applies to the pads, as before

### Requirement: Assign from the keyboard
The system SHALL start the assign from the keyboard with `P` on the chop screen; `Enter`
opens the slice edit in the listen mode and stays the commit in the assign mode, and the
`chop.commit` action keeps "no plan — start, plan — apply" for device buttons. With the
slice edit open neither `P` nor a device commit starts the assign: `Esc` comes first.

#### Scenario: P starts the assign
- **WHEN** the chop screen is open in the listen mode and the owner presses `P`
- **THEN** the assign mode starts by hand from slice 1, as it did from `Enter` before

#### Scenario: No assign from the edit
- **WHEN** the slice edit is open and the owner presses `P` or the device commit button
- **THEN** the assign does not start and the slice edit stays open

### Requirement: The assign mode ignores the rest

Assign SHALL ignore Chop actions except pads, `Tab` (by hand / in order), `Enter` (apply), `Esc` (back), slice selection, Undo and Redo.
`J` `L` (← →) SHALL select and play the previous or next slice and move the cursor to its start without changing cuts.
Ignored actions SHALL show the Apply and Back controls for the last input device. The ignored actions include loop, hear as pad and normalize.

#### Scenario: No stray cut during the assign
- **WHEN** the assign mode is on and the owner presses `M`, `I` `K`, `Ctrl+J`,
  `Alt+L`, `Y` and `,`
- **THEN** the cuts, the cursor, the view and the plan do not change
- **AND** the status line says how to apply or leave

#### Scenario: Pick the slice for a pad
- **WHEN** the owner selects slice 5 in Assign by hand, presses `J` three times, and hits pad C
- **THEN** the plan puts slice 2 on pad C
- **AND** the cuts do not move

#### Scenario: Assign ignores preview and gain changes
- **WHEN** a slice lies on a pad and the owner requests loop, hear as pad or normalize during Assign
- **THEN** the plan, playback settings, gain and Undo history stay the same
- **AND** the status line names Apply and Back

### Requirement: Slice bounds from the keyboard
The system SHALL move the bounds of the selected slice in the listen mode with a two-hand
chord: `Ctrl+J` `Ctrl+L` move its left bound (the start), `Alt+J` `Alt+L` its right bound
(the end), the arrows with the same modifiers too; a bound steps like the cursor (see
"Cursor modes"): a tap 1/128 of the visible wave, a held key speeds up to 1/32 per repeat;
the status line says which pads changed, as after a slice edit.

#### Scenario: Ctrl and Alt name the bound
- **WHEN** the chop screen is open in the listen mode and the owner presses `Ctrl+J`, then
  `Alt+L`
- **THEN** the start of the selected slice moves a step left, its end moves a step right,
  and the pads linked to the changed slices follow

### Requirement: The cursor and the zoom on the right hand
The system SHALL, on the chop screen outside the edit mode, move the cursor with `J` `L`
(and `←` `→`) and zoom the wave around the zoom anchor with `I` (in) and `K` (out), also
`↑` `↓`. The cursor step follows the view, so zooming in is its fine step; holding a key
repeats it. The slice under the
cursor is the selected one, as before; the slices are not walked with up and down.

#### Scenario: Zoom on I and K
- **WHEN** the chop screen is open and the owner presses `I` twice and then `K`
- **THEN** the view zooms in twice and out once around the cursor; the cursor stays

#### Scenario: Minus and equal do not zoom
- **WHEN** the chop screen is open and the owner presses `−` or `=`
- **THEN** the view does not change

### Requirement: Cut and region at the cursor
The system SHALL put the actions at the cursor on the bottom row of the right hand: `M`
cuts at the cursor, `,` starts the region at the cursor, `.` ends it there, `Ctrl+,`
makes the region the whole sample again.

#### Scenario: Region on comma and dot
- **WHEN** the cursor stands at 0.5 s and the owner presses `,`, moves the cursor to 1.5 s
  and presses `.`
- **THEN** the region is 0.5 s – 1.5 s, and `Ctrl+,` brings back the whole sample

### Requirement: Equal parts on a letter
The system SHALL step the equal parts with `Y` on the chop screen, away from the keys the
right hand moves with; `Tab` switches in order / by hand in the assign mode.

#### Scenario: Y steps the parts
- **WHEN** the chop screen is open in the listen mode and the owner presses `Y`
- **THEN** the sample is cut into the next count of equal parts

### Requirement: Play modes
`O` SHALL cycle Chop play modes in this order:
- "the slice": the whole slice under the cursor.
- "to the end": cursor to region end, or sample end without a region.
- "to the cut": cursor to its slice's end.
A green bar directly above the wave SHALL always show the next play span and follow cursor and cuts immediately.
Help SHALL name the mode.
Chop SHALL open in "the slice" without saving the mode.

#### Scenario: To the cut
- **WHEN** the cursor stands in the middle of slice 3, the mode is "to the cut" and the
  owner presses play
- **THEN** playback runs from the cursor to the end of slice 3 and stops there

#### Scenario: The slice
- **WHEN** the cursor stands in the middle of slice 3, the mode is "the slice" and the
  owner presses play
- **THEN** the whole slice 3 plays, from its start

#### Scenario: The bar shows what plays
- **WHEN** the owner presses `O` and moves the cursor into the next slice
- **THEN** the green bar above the wave changes at once to the span the next play covers,
  and the help line names the mode

#### Scenario: Chop opens in the slice play range
- **WHEN** the owner opens a new chop with cuts, puts the cursor in the middle of slice 2 and presses play
- **THEN** the whole slice 2 plays, from its start
- **AND** one press of `O` selects "to the end"

### Requirement: The chop screen opens in silence

Outside an active pattern recording phase, opening Chop SHALL fade sounding pad voices without a click. Preview SHALL remain untouched and listen-mode pad hits SHALL keep their slice behavior. Entering Chop during CountIn, Recording or Finishing SHALL NOT hush the rhythm or change recording phase. Leaving Chop SHALL stop no pad voices.

#### Scenario: A long pad fades on entry
- **WHEN** a one-shot pad plays a long sample and the owner presses F3 outside an active pattern recording phase
- **THEN** the pad fades out without a click as the chop screen opens

#### Scenario: Slices still play after the hush
- **WHEN** the chop screen opened with the pads hushed and the owner hits a pad outside pattern work
- **THEN** the slice of that pad plays, as in the listen mode

#### Scenario: Enter Chop during recording without interrupting the rhythm
- **WHEN** F3 or its learned action opens Chop during pattern count-in, recording or finishing
- **THEN** existing pad voices and the clock continue without a new hush or recording restart
- **AND** real pad hits retain their accepted capture or warm-up roles

### Requirement: The cuts belong to the file
The Chop header SHALL name the file ("cuts of break.wav").
Each slice SHALL show its pads, excluding `all` and `pad` sources.
Opening from a slice pad SHALL select its slice.
Opening from a whole-file pad SHALL start a fresh whole-file chop without cuts (42).
The older chop SHALL stay with its pads, which keep their slices and follow its cuts (45).
Undo SHALL restore that older chop on screen.

#### Scenario: Open from a slice pad
- **WHEN** slices 1–8 of a break lie on pads 5–12 and the owner presses F3 on pad 7
- **THEN** the header says "cuts of break.wav", slice 3 is selected, and every slice shows its pad

#### Scenario: Open from the whole-file pad
- **WHEN** slices of a break lie on pads 2-1…2-8, pad 1-1 plays the whole break and the owner presses F3 on pad 1-1
- **THEN** the break opens with no cuts, the pads 2-1…2-8 play what they played and still say `slice 1`…`slice 8`, and the status says that the older chop stays with its pads

#### Scenario: Undo the fresh chop
- **WHEN** the owner presses `Ctrl+Z` right after a fresh chop opened
- **THEN** the older chop is on the screen again with its cuts, and the pads 2-1…2-8 follow their slices as all along

### Requirement: The region keeps the pads outside it
The system SHALL leave a pad that plays a slice falling outside a new region playing what it played: it gets its own bounds (`pad`) instead of moving onto a slice left in the region; the status names the pads that changed and undo links them back.

#### Scenario: A region over a laid-out break
- **WHEN** 9 slices lie on pads 1–9 and the owner sets the region start at the start of slice 9
- **THEN** pads 1–8 play what they played and say `pad`; pad 9 still follows its slice (now slice 1 of the region); undo brings the 9 slices and the links back

### Requirement: Undo keeps the slice under the cursor
The system SHALL, after an undo on the chop screen, select the slice under the cursor, so the slice line, the edit and the bounds act on the slice the cursor stands in.

#### Scenario: Edit after an undo
- **WHEN** the cursor stands in slice 9, the owner undoes a region and opens the slice edit
- **THEN** the edit is on slice 9

### Requirement: Slices on pads are marked
The system SHALL mark in the row over the wave where every slice lies: a slice on a pad gets a plate in the color of the bank of its first pad across the slice's width, with the slice number and its pads on it (`5 2-Q`); a slice on no pad shows its number with a dim `○` and no plate. The bank row of the chop screen is shown in the listen mode too and marks the banks that hold slices of this file. While slices with `○` stand next to slices on pads, the hint says how to place them.

#### Scenario: A cut leaves a slice on no pad
- **WHEN** slices 1–8 lie on pads and the owner cuts inside slice 5
- **THEN** slice 5 wears a plate in the color of its bank saying `5 1-A`, the new slice 6 shows a dim `○` and no plate, and the hint says "P to pads · J L slice · pad place"

### Requirement: Banks on the chop screen

Chop SHALL change banks with PgUp, PgDn and Ctrl+1…8 in listen, assignment and slice edit. Until a slice lies on a pad, those keys SHALL turn the slice page of the chop outside pattern work. They SHALL NOT change the pad bank then. During pattern controls or active recording, those keys SHALL select real pad banks. The open chop and earlier recorded addresses SHALL remain unchanged.

#### Scenario: The next bank while chopping
- **WHEN** bank 1 is shown on the chop screen in the listen mode and the owner presses PgDn
- **THEN** bank 2 is shown and the cursor stays where it was

#### Scenario: The same keys while assigning
- **WHEN** the assign mode is open on bank 1 and the owner presses PgDn
- **THEN** bank 2 is shown, as in the listen mode

#### Scenario: Pages of the keyboard of slices
- **WHEN** a sample is cut into 20 slices, none lies on a pad, no pattern work is active and the owner presses PgDn
- **THEN** the row over the grid says `slices 17–20 · page 2/2` and the first pad key plays slice 17

#### Scenario: Chop recording uses absolute pad banks
- **WHEN** recording on Chop changes from bank 1 to bank 8 and both banks receive manual pad hits
- **THEN** A1 stores the original absolute addresses and both banks keep their real pad assignments
- **AND** a later release retains its original bank address

### Requirement: Several chops of one file
The system SHALL keep each chop with a pad-linked slice.
Fresh chops SHALL leave older chops and pads unchanged.
F3 on a pad SHALL open its slice's chop, where cuts affect only that chop's pads.
Files SHALL open the newest chop.
An unlinked chop SHALL be dropped once a newer chop of that file exists.
The header SHALL identify multiple chops: `cuts of break.wav · chop 2 of 3`.
Chops SHALL be saved with the project.

#### Scenario: Chop the same sample again
- **WHEN** slices 1–8 of a break lie on pads 2-1…2-8, the owner opens the whole-file pad 1-1 with F3, cuts the break in 4 and lays them on pads 3-1…3-4
- **THEN** pads 2-1…2-8 still say `slice 1`…`slice 8` and play what they played, pads 3-1…3-4 say `slice 1`…`slice 4`

#### Scenario: Back to an older pad
- **WHEN** after that the owner presses F3 on pad 2-3
- **THEN** the chop screen shows the 8 slices of the first chop with slice 3 selected, and the header says `chop 1 of 2`

#### Scenario: A cut moves only its own pads
- **WHEN** the owner moves the start of slice 3 in that first chop
- **THEN** pad 2-3 starts later and pads 3-1…3-4 do not change

#### Scenario: Saved and opened
- **WHEN** the project with both chops is saved and opened again
- **THEN** F3 on pad 2-3 opens the first chop and F3 on pad 3-2 the second, each with its cuts

#### Scenario: A project saved before
- **WHEN** a project saved before this change has pads linked to a chop that is no longer in it, and the owner presses F3 on one of them
- **THEN** the chop opens with the cuts at the starts and ends of those pads, and the pads say `slice N` again

### Requirement: Loop the play
`Alt+O` SHALL toggle Chop looping, with its state next to the play mode in help (`loop: on`).
Chop SHALL open with looping off.
With looping on, `Space` SHALL repeat the play-mode span (to the end, to the cut, the slice) from its start until `Space` stops it.
With looping off, `Space` SHALL play once as before.

#### Scenario: The slice over and over
- **WHEN** the play mode is "slice", the loop is on, the cursor stands in slice 3 and the owner presses `Space` and waits three times the length of slice 3
- **THEN** slice 3 plays three times in a row and goes on

#### Scenario: Space stops the loop
- **WHEN** the loop plays and the owner presses `Space`
- **THEN** the sound stops

### Requirement: Loop changes during a preview

During an active preview, Loop On SHALL repeat the current play-mode span from the next turn. Loop Off SHALL let the current turn end. Neither change SHALL restart the current turn. When the preview is idle, changing Loop SHALL leave the preview silent until Play.

#### Scenario: Loop starts and ends during Chop playback
- **WHEN** the owner starts a Chop preview with Loop Off and enables Loop while the preview plays
- **THEN** the current turn continues and the chosen span repeats
- **AND** disabling Loop lets the current turn end
- **AND** Stop ends the preview when Loop is still on

### Requirement: Loop edits and seams

A cut, slice bound or region edge moved during looping SHALL affect the next turn without stopping playback.
Each turn SHALL fade out and in at its seam without a click.

#### Scenario: Move a bound while it loops
- **WHEN** the loop plays slice 3 and the owner moves the end of slice 3 to the left
- **THEN** the next turn ends at the new end, and the sound does not stop in between

#### Scenario: No click at the seam
- **WHEN** a slice that ends loud loops
- **THEN** the render has no step at the seam larger than the slice's own, no NaN, no clipping

#### Scenario: Off plays once
- **WHEN** the loop is off and the owner presses `Space` in the slice mode
- **THEN** the slice plays once and stops

### Requirement: Play as the pad
The system SHALL switch "as pad" on and off with `Alt+P` on the chop screen; it starts
off. While it is on, what the chop screen plays (`Space`, a cursor move into a slice, a
slice pick) sounds with the volume, pitch, envelope and filter of the pad the slice under
the cursor lies on, the first such pad in pad order; a slice on no pad plays bare. A hit
on that pad does not cut the preview. The help line shows `as pad` next to the play mode
while the switch is on.

#### Scenario: Slice 3 as its pad
- **WHEN** slice 3 lies on pad W with pitch −12 and a low-pass at 500 Hz, "as pad" is on and the owner plays slice 3
- **THEN** the render is an octave lower and has less than a tenth of the energy above 2 kHz that slice 3 has bare

#### Scenario: Off plays bare
- **WHEN** "as pad" is off and the owner plays slice 3
- **THEN** the render is the bare slice, sample for sample

#### Scenario: A slice on no pad
- **WHEN** "as pad" is on and the slice under the cursor lies on no pad
- **THEN** it plays bare

#### Scenario: The switch in the help line
- **WHEN** the owner presses `Alt+P` on the chop screen
- **THEN** the help line says `as pad` next to the play mode; `Alt+P` again takes it away

### Requirement: One rule for the hits

Chop SHALL share one threshold for cursor hits, snapped cuts, hit marks and hit chopping.
Hits SHALL count within that threshold below the region's loudest hit.
The threshold SHALL stay -12 dB until H, Shift+H, a learned hit command or threshold knob sets it, then use that value.
In hits mode, `▾` SHALL mark each counted on-screen hit's start: cursor stops and hit cuts.
Owner `chop.hits` bindings, including former Ctrl+Y, SHALL use this rule.

#### Scenario: The marks are the stops
- **WHEN** hits mode is on and the screen shows four marks
- **THEN** Right from the start of the view stops at the four marks in turn

#### Scenario: Ctrl+Y cuts at the marks
- **WHEN** the owner explicitly maps Ctrl+Y to `chop.hits`, presses it and turns hits mode on
- **THEN** a mark stands at every new cut and nowhere else in the region

#### Scenario: No marks in even steps
- **WHEN** the cursor walks in even steps or cut to cut
- **THEN** no hit marks are drawn

#### Scenario: H cuts at the marks by default
- **WHEN** the default map is loaded, the owner presses H and turns hits mode on
- **THEN** a mark stands at every new cut and nowhere else in the region

### Requirement: By hits says what it replaced

The system SHALL, when H or Shift+H chops by hits over existing cuts, name the threshold,
new and previous slice counts, and the undo control in the status:
`by hits at -12 dB: 7 slices (were 16) · Ctrl+Z brings them back` after keyboard input, and
`… · P2 undo brings them back` after SMC-PAD input. With no cuts before,
the line SHALL end after the slice count. A clamped reverse command SHALL report its
threshold without claiming it replaced cuts.

#### Scenario: By hits says what it replaced
- **WHEN** the owner cut a break into 16 slices by hand, presses H and answers yes
- **THEN** the status says `by hits at -6 dB: N slices (were 16) · Ctrl+Z brings them back`
- **AND** Ctrl+Z brings the 16 slices back

#### Scenario: By hits names the SMC-PAD undo
- **WHEN** the chop has 5 slices by parts and the owner presses `cut by hits` on the SMC-PAD panel
- **THEN** the status ends with «P2 undo brings them back»

### Requirement: The header shows play

In listen and slice edit, LISTEN SHALL occupy 10 terminal cells including outer spaces: ` LISTEN   ` at rest, ` LISTEN ▶ ` during matching playback.
At rest it SHALL be dim without a blue background.
During matching playback it SHALL show `▶` with the existing blue background.
Following header text SHALL NOT move between states.
The assign badge SHALL keep its text, size and colours.

#### Scenario: The header shows play
- **WHEN** the chop screen is open and the owner presses `Space`
- **THEN** the header says `LISTEN ▶` with the blue background; after the second
  `Space` and the preview stops, it says dim `LISTEN` if no matching pad still sounds

#### Scenario: Chop listen badge has fixed width
- **WHEN** Chop changes between silence and playback
- **THEN** the LISTEN badge occupies the same 10 terminal cells and the file name and
  remaining header text stay in the same columns

### Requirement: Chop listen badge follows matching playback

Chop preview or a linked pad voice of the open chop SHALL light LISTEN, including positions outside the waveform view.
Pads of another sample or chop, old-project voices and effect tails alone SHALL NOT light it.
This indicator SHALL NOT change sound, transport or edit commands.

#### Scenario: Chop listen badge lights only while playback runs
- **WHEN** a Chop preview or linked slice pad starts and then ends or is released
- **THEN** LISTEN lights blue with `▶` while it plays and returns to dim without `▶`
  when neither the preview nor a linked pad of this chop still sounds
- **AND** keyboard pads, raw notes and learned pad buttons give the same result

#### Scenario: Chop listen badge stays lit beyond the waveform view
- **WHEN** a linked pad still plays but its position is outside the zoomed waveform view
- **THEN** the green line is hidden outside the view but LISTEN stays blue with `▶`

### Requirement: Named assign order action

On Chop, the system SHALL bind Tab to `chop.assign_order`. It SHALL switch by-hand and
in-order assignment only while an assign plan is open, with the same plan and undo
behavior as the former `edit.param_next`. It SHALL do nothing in listen or slice edit
and SHALL NOT apply a plan. Existing owner keymaps and learned controls for
`edit.param_next` and `chop.auto_mode_next` SHALL keep switching the order while
assigning. Threshold commands SHALL stay ignored while assigning.

#### Scenario: Tab has the named assign order action
- **WHEN** a by-hand plan with no placed slice is open and the owner presses Tab
- **THEN** the plan switches to in-order with no target until one is selected
- **AND** the next Tab returns to an empty by-hand plan without applying either plan

#### Scenario: Old parameter binding still switches assign order
- **WHEN** a learned controller button or owner key sends `edit.param_next` while assigning
- **THEN** it switches by-hand and in-order as Tab does

#### Scenario: Old auto mode binding still switches assign order
- **WHEN** an owner binding sends `chop.auto_mode_next` while assigning
- **THEN** it keeps its former order-switching behavior and does not apply the plan

#### Scenario: Assign order does not edit a listening slice
- **WHEN** `chop.assign_order` is sent in listen or slice edit
- **THEN** cuts, selection, bounds and playback stay unchanged and no plan opens

#### Scenario: New hit keys stay deaf while assigning
- **WHEN** an assign plan is open and the owner presses H or Shift+H
- **THEN** cuts, threshold and plan stay unchanged and the status names apply and back

### Requirement: An assign order switch asks before placed slices go

With planned slices that are not on pads yet, a switch of the assign order SHALL ask first. The question SHALL name the planned slices that go and the undo. One undo SHALL bring them back. Slices placed by hand are already on their pads, so a switch from by hand SHALL NOT ask.

#### Scenario: A switch with placed slices asks
- **WHEN** an in-order plan from pad 1 has 5 slices planned and the owner presses Tab and answers yes
- **THEN** the placement is by hand with nothing planned and a notice says «by hand · P2 undo brings 5 back»
- **AND** one undo brings back the in-order plan of 5 slices

#### Scenario: A switch from by hand asks nothing
- **WHEN** 2 of 5 slices are on pads by hand and the owner presses Tab
- **THEN** the plan is in order without a question, and the 2 pads keep their slices

### Requirement: Pad playback line on Chop

In listen or slice edit, a pad playing a slice of the open chop SHALL show a thin green line at its actual sample position.
Keyboard pads, raw MIDI notes and learned pad buttons SHALL give the same display.
The line SHALL follow real playback, including pitch and retrigger, and disappear when the voice ends.
It SHALL use the current wave view in Braille and picture modes.

#### Scenario: Keyboard pad shows the Chop playback line
- **WHEN** a linked slice is open on Chop in listen or slice edit, the owner hits its
  keyboard pad and the real audio callback advances that pad voice
- **THEN** the green line follows that voice's frame position in the waveform
- **AND** the cursor keeps the existing hit selection but does not follow playback

#### Scenario: MIDI pad shows the same Chop playback line
- **WHEN** the same linked slice is hit from a raw MIDI note or explicitly learned pad
  button through the real dispatch and audio queues
- **THEN** the green line follows the same sounding position as the keyboard path
- **AND** no extra pad hit or preview is started to supply that position

#### Scenario: Chop pad line follows pitch and retrigger
- **WHEN** a linked slice pad plays with changed pitch or is hit again on Chop
- **THEN** the green line follows the voice's real sample position and returns to
  that slice's start on the new hit, not elapsed UI time or a bare preview's speed

#### Scenario: Chop pad line ends with its voice
- **WHEN** a displayed pad voice reaches its end, finishes its gate release or is stopped
- **THEN** that voice's green line disappears without starting or stopping another voice

### Requirement: Chop pad line is display only

The pad line SHALL only display the position of the sounding pad. Drawing SHALL NOT add hits or previews, change sound, move the edit cursor or change hit-driven slice selection. Cut here and M SHALL use the stationary edit cursor, independent of the pad and preview playback positions. Space, transport, previews and assignment SHALL keep their existing behavior.

#### Scenario: Chop pad line keeps transport and edits unchanged
- **WHEN** a linked pad sounds on Chop and the player moves the cursor, presses M or uses Space
- **THEN** Cut here and M use the stationary edit cursor without following either playback line
- **AND** Space preview, bare slice previews and assignment previews keep their playback line behavior

### Requirement: Chop pad line rejects unrelated input

The pad line SHALL NOT show another sample's position or retain an old project's position.
Silent, blocked or queue-rejected hits SHALL NOT create a new playback line.

#### Scenario: Chop pad line rejects unrelated and silent hits
- **WHEN** a pad plays another sample, the project changes, a question or learn blocks
  a new hit, or the audio queue rejects a new hit
- **THEN** no line is created from that unrelated, old-project, blocked or rejected hit
- **AND** an already sounding matching voice keeps its valid position until it ends

### Requirement: Portable chop state

Moving a project folder SHALL preserve every saved chop's region, cuts, cut IDs, epoch and next ID.
This SHALL include cuts with no assigned pad inside an older pad-linked variant.
F3 on a linked pad SHALL open its saved variant.
A bound edit SHALL affect only that variant's linked pads.
Pad sound settings and restored slice sound SHALL remain unchanged for keyboard and controller input.

#### Scenario: Moving keeps unassigned cuts of older chops
- **WHEN** several pad-linked variants contain extra cuts with no assigned pad and the project folder moves
- **THEN** opening a pad from each variant restores every saved cut and its original identity
- **AND** those cuts survive saving and opening the moved project again

#### Scenario: Editing a moved chop changes only its linked pads
- **WHEN** keyboard or raw MIDI input moves a bound in one restored variant
- **THEN** only pads linked to that variant follow the bound
- **AND** the cuts, links and sound settings of the other variants stay unchanged

#### Scenario: Moved slices keep their sound
- **WHEN** restored slice pads render before and after project relocation with matching input, velocity and engine state
- **THEN** each matching output agrees sample for sample
- **AND** automatic checks find no non-finite samples or clipping and check expected silence and hit timing within one sample

### Requirement: Zoom without releasing the bound modifier

On Chop, the owner SHALL be able to move a slice bound and zoom without releasing Ctrl or Alt.
Ctrl/Alt+I SHALL zoom in and Ctrl/Alt+K SHALL zoom out around the zoom anchor.
Zoom SHALL preserve slice boundaries, the cursor and the selected slice.
It SHALL NOT change which bound Ctrl or Alt addresses.
Existing assignment and higher-priority input modes SHALL continue to block underlying zoom actions.

#### Scenario: Zoom between bound edits with the modifier held
- **WHEN** the owner holds Ctrl or Alt, moves a bound, presses and holds I, presses K and moves the bound again
- **THEN** the view zooms in and out without a modifier release, with slice edit open or closed
- **AND** zoom leaves the cursor, selection and boundaries unchanged, while each bound command edits only its original bound

### Requirement: Chop previews remain separate from pattern recording

Space, cursor audition and slice preview SHALL retain their preview roles during pattern work. Their audio SHALL NOT become recorded pad events. Slice selection from real linked-pad hits SHALL retain its existing behavior. After pattern work ends, new pad input SHALL return to normal Chop routing while earlier holds keep their original releases.

#### Scenario: Preview a slice without recording a pattern hit
- **WHEN** pattern recording runs on Chop and Space or cursor audition plays a slice
- **THEN** that preview does not add a raw row or change the recording clock
- **AND** an actual linked-pad hit still records its absolute pad and selects its matching slice

### Requirement: The slice edit uses the pad edit frame

While the slice edit is open, the Chop right column SHALL show an edit frame titled `EDIT · BOUNDS` with the page lit, as the pad edit. A block line SHALL name the selected slice. Rows SHALL show `start`, `end`, `length` and `cursor` with their units. The selected bound SHALL be bright with `▸`. `length` and `cursor` SHALL be dim. Closing the edit SHALL restore the slice line.

#### Scenario: The slice edit uses the pad edit frame
- **WHEN** the owner opens the slice edit on slice 4 at 80x26 and 120x40, then presses K
- **THEN** the right column shows the frame `EDIT · BOUNDS` and `─ SLICE 4 ─`, with `start` bright first and `end` bright after K
- **AND** `length` and `cursor` are dim, and Esc restores the slice line

### Requirement: Chop opens from the selected pad

The Pads actions SHALL have `chop`. It SHALL open Chop for the sound of the selected pad, as F3 does. A whole file SHALL open on the first slice page. A pad of a slice SHALL open on the bank of that pad with its slice selected. On an empty pad, a notice SHALL name the pad and Pads SHALL stay.

#### Scenario: The chop cell opens the slice of the pad
- **WHEN** slice 20 of 40 lies on the selected pad and the owner presses the chop cell
- **THEN** Chop opens on that sound and the bank of that pad with slice 20 selected

#### Scenario: A whole file opens on the first slice page
- **WHEN** the selected pad on bank 3 plays a whole file and the owner presses the chop cell
- **AND** the owner cuts the file into 40 slices
- **THEN** the row over the grid says `slices 1–16 · page 1/3`

#### Scenario: The chop cell on an empty pad
- **WHEN** the selected pad is empty and the owner presses the chop cell
- **THEN** a notice names the empty pad and Pads stays open

### Requirement: Each chop keeps its slice page

Each chop SHALL keep its own slice page. When Chop opens, from a pad or from Files, the page SHALL be the page of the selected slice. The page keys SHALL turn that page while the slice keys show and SHALL NOT change the pad bank. The row over the slice keys SHALL name the page and the page count. A page past the last slice SHALL show the last page.

#### Scenario: A turned slice page keeps the pad bank
- **WHEN** Pads shows bank 3, the owner opens a chop of 40 slices, presses PgDn and goes back to Pads
- **THEN** Chop said `slices 17–32 · page 2/3` and Pads shows bank 3

#### Scenario: Files opens the page of the selected slice
- **WHEN** a chop of 40 slices on no pad has slice 35 selected
- **AND** the owner opens that file in Chop from Files
- **THEN** the row over the grid says `slices 33–40 · page 3/3`

#### Scenario: Fewer slices show the last page
- **WHEN** the slice keys show page 3 of a chop and the owner deletes cuts until 10 slices stay
- **THEN** the row over the grid says `slices 1–10 · page 1/1` and the first pad key plays slice 1

### Requirement: One Undo restores an Assign apply

An Assign apply SHALL write one history step with every pad that it changes, as it was before the apply. One Undo SHALL restore every target: old sounds come back and empty targets become empty. The chop and its cuts SHALL stay.

#### Scenario: Undo brings back the replaced pads
- **WHEN** the owner applies four slices on two used and two empty pads of two banks and then presses Undo once
- **THEN** the two used pads play their old sounds, the two others are empty, and the chop keeps its cuts

### Requirement: The zoom anchor is the point touched last

Each chop SHALL keep a zoom anchor. The anchor SHALL be the cursor, the slice start, the slice end, the region start or the region end. A move of a slice bound or a region edge SHALL make that point the anchor. A cursor move, a pad hit, a slice selection and a new chop SHALL make the cursor the anchor. The anchor SHALL follow its point when an undo moves it. When the anchor point stops to exist, the cursor SHALL become the anchor.

#### Scenario: Zoom around the slice start
- **WHEN** the owner moves the start of the selected slice and then zooms in
- **THEN** the slice start stays at its place of the picture

#### Scenario: Zoom around the slice end with the knob
- **WHEN** the owner turns the slice end knob and then turns the zoom knob
- **THEN** the slice end stays at its place of the picture

#### Scenario: Zoom around the region start
- **WHEN** the owner moves the region start and then zooms in
- **THEN** the region start stays at its place of the picture

#### Scenario: A cursor move takes the anchor back
- **WHEN** the owner moves the slice end, then moves the cursor and then zooms in
- **THEN** the cursor stays at its place of the picture

#### Scenario: A pad hit takes the anchor back
- **WHEN** the owner moves the slice start, then selects another slice with a pad hit and then zooms in
- **THEN** the cursor stays at its place of the picture

#### Scenario: The anchor follows an undo
- **WHEN** the owner moves the slice end, undoes the move and then zooms in
- **THEN** the slice end at its old position stays at its place of the picture

#### Scenario: A deleted anchor gives the anchor to the cursor
- **WHEN** the owner moves the slice start, deletes that cut and then zooms in
- **THEN** the cursor stays at its place of the picture

#### Scenario: The cursor comes back after a zoom around a bound
- **WHEN** a zoom around the slice end puts the cursor out of the view and the owner moves the cursor
- **THEN** the view shifts so the cursor is visible again

### Requirement: Join a slice with its neighbour

In the slice edit, the panel SHALL show `join left` and `join right`. `join left` SHALL remove the left bound of the selected slice. `join right` SHALL remove its right bound. While the panel shows these cells, the wave SHALL mark both bounds of the selected slice. A cell without a neighbour slice SHALL be dim, and a press SHALL show a notice that says why. After a join, a notice SHALL name the joined slices.

#### Scenario: Join left names the joined slices
- **WHEN** the owner selects slice 3 of 4, opens the slice edit and presses `join left`
- **THEN** a notice says «slices 2 and 3 joined» and the chop has 3 slices

#### Scenario: The slice edit marks the bounds to join
- **WHEN** the owner selects slice 3 of 4 and holds PAD BANK in the slice edit
- **THEN** the panel shows `join left` and `join right`, and the wave marks the left and the right bound of slice 3

#### Scenario: The first slice has no left neighbour
- **WHEN** the owner selects slice 1 of 4 in the slice edit and presses `join left`
- **THEN** the cell is dim, the chop keeps 4 slices and a notice says «slice 1 has no slice on the left»

#### Scenario: One slice has nothing to join
- **WHEN** the chop has one slice and the owner presses `join right` in the slice edit
- **THEN** both cells are dim, the chop keeps one slice and a notice says «nothing to join: one slice»

### Requirement: Trim silence

Chop SHALL have `trim silence` on device pad P12. A sound is a sample louder than −50 dB below the peak of the file. A press SHALL move the trim start to the first sound and the trim end to the last sound. Without cuts, it SHALL act at once. With cuts, it SHALL ask first, because cuts in the trimmed parts go. The cell SHALL be grey while the trim already sits on the first and the last sound. One undo SHALL bring back the trim and the cuts.

#### Scenario: Trim silence without cuts acts at once
- **WHEN** a sample without cuts has 0.5 s of silence at the start and 1 s at the end, and the owner presses `trim silence`
- **THEN** the trim start sits at the first sound and the trim end at the last sound, and no question shows

#### Scenario: Trim silence with cuts asks first
- **WHEN** the chop has cuts and the owner presses `trim silence`
- **THEN** a question asks before the trim changes, and after yes one undo brings back the trim and the cuts

#### Scenario: Trim silence without silence is grey
- **WHEN** the trim already sits on the first and the last sound and the owner holds PAD BANK on Chop
- **THEN** `trim silence` is grey and a press says «no silence to trim»

### Requirement: Remove all cuts

Chop SHALL have `Clear cuts` on Sample P8 and on the `Delete` key. It SHALL be grey while the chop has no cut. When cuts made by hand would go, a press SHALL ask «Remove N cuts?». P4 is yes and P1 is no. Cuts made by the program SHALL go without a question. After it, the chop SHALL have one slice. Pads linked to the old slices SHALL keep their sound, as after `equal parts`. A notice SHALL say «N cuts removed · P2 undo brings them back».

#### Scenario: Remove all cuts asks and can be undone
- **WHEN** the chop has 6 cuts made by hand and the owner presses `Clear cuts` and answers yes
- **THEN** the chop has one slice and a notice says «6 cuts removed · P2 undo brings them back»
- **AND** one undo brings back the 6 cuts

#### Scenario: The Delete key removes all cuts
- **WHEN** the chop has cuts by hits only and the owner presses Delete on Chop
- **THEN** the chop has one slice without a question

### Requirement: In order waits for the start pad

In an in-order Assign plan, `Enter` and device pad 4 SHALL place no slice until the owner hits the start pad. A press before the hit SHALL say «hit the start pad first». After the hit, `Enter` or device pad 4 SHALL apply the plan from that pad, with the overwrite question when pads are taken.

#### Scenario: Enter before the start pad places nothing
- **WHEN** an Assign plan is in order without a start pad and the owner presses `Enter`
- **THEN** no slice is placed and a notice says «hit the start pad first»

#### Scenario: Enter after the start pad applies the plan
- **WHEN** an Assign plan is in order, the owner hits pad 9 and presses `Enter`
- **THEN** slice 1 is on pad 9 and the other slices follow it

### Requirement: Repeat short Chop slices

With Loop on, Chop SHALL repeat each nonempty preview interval until an explicit stop or a new playback selection.
Each turn SHALL use the current edges at its start. The seam fade SHALL fit the turn.
Before pad assignment, a slice pad SHALL repeat its own slice with Loop on, independent of the Play range.
With Loop off, a slice pad SHALL play its slice once. Assigned pads SHALL keep their pad playback settings.

#### Scenario: Short Chop loops follow both edges

- **WHEN** the owner shortens a playing loop to 10 ms and then to 1 ms and makes it longer again
- **THEN** the preview repeats at each length and stops on STOP

#### Scenario: Start a short Chop loop

- **WHEN** playback starts with Loop on and the interval already contains 1 ms of sound
- **THEN** the preview repeats that interval until stopped

#### Scenario: Loop a slice from its pad

- **WHEN** Loop is on and the owner hits an unassigned slice on the keyboard or the SMC-PAD
- **THEN** the preview repeats the selected slice and follows its edges, even with the Play range set to `to end`
- **AND** with Loop off the same input plays the slice once

### Requirement: Auto cut selects the method and knob 7 sets the amount

`auto cut` SHALL be the only Chop cell for program cuts. Its state SHALL be `off`, `hand cuts`, or the method (`by hits` or `equal`) and the slice count. With program cuts, a press SHALL select the other method and cut with its last amount. Otherwise a press SHALL cut with the current method, after the existing question for hand cuts. SMC-PAD knob 7 SHALL change the amount of the current method in the two directions. H, Shift+H and Y SHALL keep their actions and set the method.

#### Scenario: Auto cut switches the method
- **WHEN** the chop is cut by hits into 9 slices and the owner presses `auto cut`
- **THEN** the chop is cut into equal parts and the cell reads «equal» with the new count
- **AND** one more press cuts by hits again with the threshold used before

#### Scenario: Knob 7 changes the number of equal parts
- **WHEN** the chop is cut into 8 equal parts and the owner turns knob 7 one step up and then two steps down
- **THEN** the chop has 16 parts and then 4 parts, and the cell follows

#### Scenario: Knob 7 keeps the hit threshold in by hits
- **WHEN** the chop is cut by hits and the owner turns knob 7 one step down
- **THEN** the chop is cut by hits at the next higher threshold with fewer slices, as Shift+H does

#### Scenario: Auto cut shows hand cuts
- **WHEN** the owner adds a cut with `cut here` to a chop cut by hits
- **THEN** the cell reads «hand cuts»
- **AND** a press asks before it replaces the cuts

#### Scenario: An amount event waits behind Help or a question
- **WHEN** an amount event is in the MIDI queue and Help, a question or a placement plan opens before it acts
- **THEN** the event changes neither the cuts nor the amount
- **AND** the open view stays unchanged

### Requirement: A new chop of a trimmed pad covers the trim

The owner can open Chop from a pad that plays its own piece of a file when no chop of that file exists. Then the new chop SHALL use that piece as the Chop region.
The chop SHALL add no cuts at the piece edges. Slice 1 SHALL start at the piece start.
The pad SHALL keep its piece until the owner puts a slice on that pad.
An existing chop of the file SHALL keep its region and its cuts.

#### Scenario: Chop inside the trim

- **WHEN** pad 1 plays frames 20 000 to 70 000 of a recording and the owner opens Chop from it
- **THEN** the Chop region is 20 000 to 70 000, the chop has no cuts and slice 1 starts at 20 000

#### Scenario: The trimmed pad keeps its trim after the slices go to other pads

- **WHEN** the owner chops inside the trim of pad 1 and puts the slices on pads 5 to 8
- **THEN** pad 1 still plays frames 20 000 to 70 000 and pads 5 to 8 play slices inside that piece
