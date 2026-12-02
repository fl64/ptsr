# sample-loading Specification

## Purpose
Files screen and sample loading: folders and audio files next to the pad grid, background decoding and resampling, samples replaced while they play.

## Requirements

### Requirement: Files screen
Files (F6) SHALL show the current bank's pad grid left, with sounds, missing files and loading progress, and current-folder audio files and folders right.
Keys and controllers SHALL navigate into folders and up.
Held up/down SHALL repeat selection.
`Enter` on a file SHALL take it in hand, then a pad hit SHALL place it.
Another `Enter` SHALL use the selected pad.
`Ctrl+Enter` SHALL load that pad immediately and close Files.

#### Scenario: Enter takes the file, a hit places it
- **WHEN** the owner presses `Enter` on a file and then hits pad W
- **THEN** the file is in hand after `Enter` and lies on pad W after the hit

#### Scenario: Ctrl+Enter puts the file on the selected pad
- **WHEN** a pad is selected and the owner presses `Ctrl+Enter` on a file
- **THEN** the file loads onto that pad, the files screen closes, and the pads screen shows the file on the pad

#### Scenario: See where the file goes
- **WHEN** the owner takes a file in hand with `Enter` on the files screen
- **THEN** the file line is highlighted as "in hand", the pad grid next to it is highlighted, and the help line says to hit a pad or press Esc

### Requirement: A file in hand keeps the list

While a file is in hand on Files, Up and Down SHALL select a target pad row, and LEFT and RIGHT SHALL select the target bank. The file list, its selection and its filter SHALL stay until the owner places the file or puts it back.
With a file in hand, `Ctrl+Enter` SHALL load that file.

#### Scenario: A file in hand gives the arrows to the target pad
- **WHEN** the owner takes a file in hand and presses Down, then RIGHT
- **THEN** the target pad moves one row down, the bank changes, and the folder and the file selection stay
- **AND** after the owner puts the file back, Down selects the next file and LEFT opens the parent folder

### Requirement: Files starting folder and folder actions

`Enter` and `Ctrl+Enter` on a folder SHALL open it.
First start SHALL open the samples root, default `~/ptsr/samples`.
With a project open, Files SHALL start in its `samples/` folder, unless that folder has no audio files or folders yet.
In that case, Files SHALL start in the last browsed folder.

#### Scenario: Into a folder and back
- **WHEN** the owner selects a folder and presses → or Enter, then presses ←
- **THEN** the screen shows the folder's contents, then the parent folder again with the same folder selected

#### Scenario: First start in the samples root
- **WHEN** the program starts for the first time and the owner opens the files screen
- **THEN** the screen shows the samples root folder

#### Scenario: The project's samples come first
- **WHEN** a project whose `samples/` holds material is open and the owner opens the files screen
- **THEN** the screen starts in that project's `samples/` folder

#### Scenario: Holding the arrow scrolls the list
- **WHEN** the owner holds the down arrow on the files screen
- **THEN** the selection keeps moving down the list while the key is held

#### Scenario: A new project starts where you browsed
- **WHEN** the owner browsed `~/Music/breaks`, creates the project "beat2" and opens the files screen
- **THEN** the screen shows `~/Music/breaks`, not the empty `beat2/samples/`

### Requirement: Formats and background loading
The system SHALL load WAV, FLAC, AIFF, MP3 and OGG in a background thread, resample them to the system sample rate, and never interrupt the sound while loading.

#### Scenario: Loading a long file during play
- **WHEN** the owner loads a 5-minute file while pads are playing
- **THEN** the pads sound without dropouts, the file becomes available after loading, the status shows progress

#### Scenario: Broken file
- **WHEN** a file cannot be decoded
- **THEN** the program shows a clear message, the pad keeps its old sound, and the program keeps working

### Requirement: Replacing a sample while it plays
The system SHALL let a voice that is already playing finish with its old sample when the pad gets a new one, without a click or a dropout.

#### Scenario: New sample on a sounding pad
- **WHEN** a long sample plays on pad Q and the owner puts another file on Q
- **THEN** the old sound plays on, and the next hit on Q plays the new file

### Requirement: Filter and favorites
The system SHALL let the owner filter the files screen by name and keep favorite folders, fully controlled from the keyboard and a controller.

#### Scenario: Search by name
- **WHEN** the owner types "amen" in the filter
- **THEN** the list narrows to files and folders with "amen" in the name

#### Scenario: Favorite folder
- **WHEN** the owner presses Ctrl+B on a folder, goes elsewhere and restarts the program
- **THEN** the folder is listed first with a ★ in every folder, and Enter on it opens it; in the folder that holds it the folder is listed once, with its ★, not twice

#### Scenario: Typing text in the filter
- **WHEN** the owner opens the filter line with the `/` key
- **THEN** all keys, including the pad block, type text in any layout, pads do not sound; Enter keeps the filter and closes the line, Esc clears the filter and closes the line; after the line closes, the block keys play pads again

### Requirement: Preview
The system SHALL play the audio file selected on the files screen right away, apart from the pads: the next file comes in without a click when the selection moves, and the preview stops when a folder is selected or the screen is left; `Space` turns it off and on; it is on by default.

#### Scenario: Scrolling through files
- **WHEN** the owner scrolls the list with the down arrow while the preview is on (the default)
- **THEN** only the current file sounds, the previous one stops without a click

#### Scenario: Preview off
- **WHEN** the owner presses Space on the files screen
- **THEN** the preview stops, the help line shows "preview: off", and moving through files stays silent until Space is pressed again

#### Scenario: Preview on
- **WHEN** the preview is off and the owner presses Space
- **THEN** the current file sounds, the help line shows "preview: on", and moving through files previews each of them

#### Scenario: Fast scrolling through long files
- **WHEN** the preview is on and the owner scrolls past ten long files quickly and stops on one
- **THEN** only the file the selection stopped on is played, without waiting for the skipped ones to load

### Requirement: Favorite the folder of a file
The system SHALL, on the favorite command with a file selected, mark the folder being
shown as a favorite (or unmark it) and say so in the status, naming it the folder of this
file.

#### Scenario: Ctrl+B on a file
- **WHEN** the owner is in "breaks" with a file selected and presses Ctrl+B
- **THEN** the status says "★ breaks: favorite (the folder of this file)" and one level up
  "breaks" has a star; a second Ctrl+B says "breaks: no longer a favorite (the folder of
  this file)"

### Requirement: Preview playhead
The system SHALL draw, while the preview plays on the files screen, a thin green line over the wave of the file at the place that sounds now, moving with the sound; the line is gone when the preview stops or the file ends.

#### Scenario: The line runs with the sound
- **WHEN** the preview of a 4-second file has played for 2 seconds
- **THEN** the green line stands in the middle of the wave

#### Scenario: No line when silent
- **WHEN** the preview is off, or the file has played to its end
- **THEN** no green line is drawn over the wave

### Requirement: A fresh list on F6
The system SHALL read the open folder again every time the files screen (F6) is entered,
so a file saved there while the program runs is listed; the selection stays on the file
it was on when that file is still there.

#### Scenario: A new file appears
- **WHEN** the files screen shows a folder, the owner goes to F2, a new file is saved in
  that folder, and the owner comes back to F6
- **THEN** the new file is in the list and the selection stays where it was

### Requirement: The filter is seen
The system SHALL show a line over the file list while a filter is on: `filter: <text> ·
Esc clears`; `Esc` on the files screen clears the filter first and shows the whole folder.

#### Scenario: The filter is seen
- **WHEN** the owner types `/sn` and presses `Enter`
- **THEN** the list shows the files with `sn` and the line over it says
  `filter: sn · Esc clears`

#### Scenario: Esc clears the filter
- **WHEN** the filter `sn` is on and the owner presses `Esc` on the files screen
- **THEN** the whole folder is listed and the filter line is gone

### Requirement: The wave names its file
The system SHALL name the file of the wave on the files screen next to its length.

#### Scenario: The wave names its file
- **WHEN** the owner selects `kick.wav` on the files screen
- **THEN** the wave is labelled `kick.wav · 0.33 s`

### Requirement: A relative knob selects files

On Files, a knob bound to `files.scroll` SHALL move the selected row by its signed steps and clamp at the ends. It SHALL use the existing preview behavior after selection changes. Outside Files, this target SHALL do nothing. The keyboard list keys SHALL keep their roles. While a file is in hand, the knob SHALL select the target pad, as knob 3 does, and the knob strip SHALL name it «pad».

#### Scenario: Relative file selection previews the last row
- **WHEN** Files shows several sounds and a relative knob moves past them in both directions
- **THEN** the selection stops at the list ends and the preview follows the final selected file
- **AND** skipped previews do not start after the final one

#### Scenario: Knob 1 selects the target of the file in hand
- **WHEN** the owner takes a file in hand and turns knob 1 two steps forward
- **THEN** the target pad moves two pads forward, the file selection stays and no other file plays
- **AND** a pad hit places the file in hand on the hit pad

### Requirement: A knob jumps to a letter

On Files, knob 2 of the SMC-PAD SHALL move the selection to the first row with the next or previous first letter in the list. Letters with no row SHALL be skipped. A notice SHALL show the letter, for example «letter B». The preview SHALL follow the selection. The keyboard filter SHALL stay. While a file is in hand, knob 2 SHALL do nothing, and the knob strip SHALL show it as not available.

#### Scenario: Knob 2 jumps to a letter
- **WHEN** Files lists `amen.wav`, `bass.wav`, `bell.wav` and `drum.wav`, `amen.wav` is selected, and the owner turns knob 2 one step forward
- **THEN** `bass.wav` is selected and the notice shows «letter B»
- **AND** one more step forward selects `drum.wav`

### Requirement: Files selects the target pad

On Files, knob 3 of the SMC-PAD SHALL select the target pad and knob 4 SHALL select its bank. These SHALL change the same selected pad as on Pads. The pad grid on Files SHALL mark the target pad. The knob strip SHALL name knob 3 «pad». `load to pad` SHALL load the file to that pad.

#### Scenario: Load to the pad that knob 3 selects
- **WHEN** the owner selects a file on Files, turns knob 3 to pad 2 and taps `load to pad`
- **THEN** the pad grid on Files marks pad 2 before the tap
- **AND** the file loads to pad 2, and Pads shows pad 2 selected
