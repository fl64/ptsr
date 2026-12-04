## ADDED Requirements

### Requirement: Sequenced loop notes

A pattern hit on a loop pad SHALL play the loop from its region start for the saved hit length. This SHALL apply in one-shot and gate modes. At that length, the pad release SHALL end the loop. A pattern hit SHALL NOT toggle a loop. A zero-length hit on a one-shot loop pad SHALL play to the end of the pattern. The release deadline SHALL keep its musical duration across pattern seams and tempo changes. Stop SHALL release pattern loop notes as it releases sequenced gate notes.

#### Scenario: A loop note plays the same on every lap
- **WHEN** A1 has a one-shot loop pad hit on beat 1 with a two-beat length and plays four laps at 172 BPM
- **THEN** each lap starts the loop on beat 1 and releases it on beat 3, within one output frame

#### Scenario: Stop releases a pattern loop note
- **WHEN** a pattern loop note plays and the owner stops the transport
- **THEN** the loop fades through the pad release and no later lap starts it

### Requirement: Recorded loop notes

During a recording pass, a manual hit that starts a one-shot loop SHALL record one hit. A manual stop of that loop by a hit, a mute group or Panic SHALL set the length of the recorded hit. The stop SHALL record no hit. A gate loop SHALL record its held length. A loop that plays at the end of the pass SHALL record a length to the end of the pattern.

#### Scenario: A start hit and a stop hit make one note
- **WHEN** in a recording pass, keyboard or raw MIDI hits a one-shot loop pad on beat 1 and again on beat 3
- **THEN** A1 has one hit on beat 1 with a two-beat length
- **AND** A1 has no hit on beat 3

#### Scenario: An unfinished loop records to the pattern end
- **WHEN** the owner starts a one-shot loop on beat 2 of a one-bar pass and does not stop it
- **THEN** A1 has one hit on beat 2 with a length to the end of the bar
