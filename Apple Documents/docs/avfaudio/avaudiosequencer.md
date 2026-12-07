---
title: "AVAudioSequencer"
path: /documentation/avfaudio/avaudiosequencer
url: https://developer.apple.com/documentation/avfaudio/avaudiosequencer
kind: class
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+"
---

# AVAudioSequencer

*Class*

An object that plays audio from a collection of MIDI events the system organizes into music tracks.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+

```swift
class AVAudioSequencer
```

## Topics

### Creating an audio sequencer

- [`init()`](avaudiosequencer/init().md) — Creates an audio sequencer object.
- [`init(audioEngine:)`](avaudiosequencer/init(audioengine_)~ed3698.md) — Creates an audio sequencer that the framework attaches to an audio engine instance.

### Writing to a MIDI file

- [`write(to:smpteResolution:replaceExisting:)`](avaudiosequencer/write(to_smpteresolution_replaceexisting_)~8a2bf2.md) — Creates and writes a MIDI file from the events in the sequence.

### Handling music tracks

- [`AVMusicTrack`](avmusictrack.md) — A collection of music events that you can offset, set to a muted state, modify independently from other track events, and send to a specified destination.
- [`createAndAppendTrack()`](avaudiosequencer/createandappendtrack().md) — Creates a new music track and appends it to the sequencer’s list.
- [`reverseEvents()`](avaudiosequencer/reverseevents().md) — Reverses the order of all events in all music tracks, including the tempo track.
- [`removeTrack(_:)`](avaudiosequencer/removetrack(__)~a718e4.md) — Removes the music track from the sequencer.
- [`AVMusicTrackLoopCount`](avmusictrackloopcount.md) — Options that define the number of times a track loops.

### Handling music events

- [`AVMusicEvent`](avmusicevent.md) — A base class for the events you associate with a music track.
- [`AVMusicUserEvent`](avmusicuserevent.md) — An object that represents a custom user message.
- [`AVParameterEvent`](avparameterevent.md) — An object that represents a parameter event on a music track’s destination.
- [`AVAUPresetEvent`](avaupresetevent.md) — An object that represents a preset load and change on the music track’s destination audio unit.
- [`AVExtendedTempoEvent`](avextendedtempoevent.md) — An object that represents a tempo change to a specific beats-per-minute value.
- [`AVExtendedNoteOnEvent`](avextendednoteonevent.md) — An object that represents a custom extension of a MIDI note on event.

### Handling MIDI events

- [`AVMIDINoteEvent`](avmidinoteevent.md) — An object that represents MIDI note on or off messages.
- [`AVMIDIMetaEvent`](avmidimetaevent.md) — An object that represents MIDI meta event messages.
- [`AVMIDISysexEvent`](avmidisysexevent.md) — An object that represents a MIDI system exclusive message.

### Handling MIDI channel events

- [`AVMIDIChannelEvent`](avmidichannelevent.md) — A base class for all MIDI messages that operate on a single MIDI channel.
- [`AVMIDIChannelPressureEvent`](avmidichannelpressureevent.md) — An object that represents a MIDI channel pressure message.
- [`AVMIDIProgramChangeEvent`](avmidiprogramchangeevent.md) — An object that represents a MIDI program or patch change message.
- [`AVMIDIPolyPressureEvent`](avmidipolypressureevent.md) — An object that represents a MIDI poly or key pressure event.
- [`AVMIDIPitchBendEvent`](avmidipitchbendevent.md) — An object that represents a MIDI pitch bend message.
- [`AVMIDIControlChangeEvent`](avmidicontrolchangeevent.md) — An object that represents a MIDI control change message.

### Managing sequence load options

- [`load(from:options:)`](avaudiosequencer/load(from_options_)-8o58w~1c069e.md) — Parses the data and adds its events to the sequence.
- [`load(from:options:)`](avaudiosequencer/load(from_options_)-9kb6m~572d16.md) — Loads the file the URL references and adds the events to the sequence.
- [`AVMusicSequenceLoadOptions`](avmusicsequenceloadoptions.md) — A structure that defines whether data on different MIDI channels map to multiple tracks, or whether the framework preserves the tracks as they are.

### Operating an audio sequencer

- [`prepareToPlay()`](avaudiosequencer/preparetoplay().md) — Gets ready to play the sequence by prerolling all events.
- [`start()`](avaudiosequencer/start().md) — Starts the sequencer’s player.
- [`stop()`](avaudiosequencer/stop().md) — Stops the sequencer’s player.

### Managing time stamps

- [`AVMusicTimeStamp`](avmusictimestamp.md) — A fractional number of beats.
- [`hostTime(forBeats:error:)`](avaudiosequencer/hosttime(forbeats_error_)~d8be28.md) — Gets the host time the sequence plays at the specified position.
- [`seconds(forBeats:)`](avaudiosequencer/seconds(forbeats_)~0267e3.md) — Gets the time for the specified beat position (timestamp) in the track, in seconds.

### Handling beat range

- [`beats(forHostTime:error:)`](avaudiosequencer/beats(forhosttime_error_)~17d9a9.md) — Gets the beat the system plays at the specified host time.
- [`beats(forSeconds:)`](avaudiosequencer/beats(forseconds_)~e97d39.md) — Gets the beat position (timestamp) for the specified time in the track.
- [`AVMusicTimeStampEndOfTrack`](avmusictimestampendoftrack.md) — A timestamp you use to access all events in a music track through a beat range.
- [`AVBeatRange`](avbeatrange-swift.typealias.md) — A specific time range within a music track.

### Setting the user callback

- [`setUserCallback(_:)`](avaudiosequencer/setusercallback(__)~0a2fc1.md) — Adds a callback that the sequencer calls each time it encounters a user event during playback.
- [`AVAudioSequencerUserCallback`](avaudiosequencerusercallback.md) — A callback the sequencer calls asynchronously during playback when it encounters a user event.

### Getting sequence properties

- [`isPlaying`](avaudiosequencer/isplaying.md) — A Boolean value that indicates whether the sequencer’s player is in a playing state.
- [`rate`](avaudiosequencer/rate.md) — The playback rate of the sequencer’s player.
- [`tracks`](avaudiosequencer/tracks.md) — An array that contains all the tracks in the sequence.
- [`currentPositionInBeats`](avaudiosequencer/currentpositioninbeats.md) — The current playback position, in beats.
- [`currentPositionInSeconds`](avaudiosequencer/currentpositioninseconds.md) — The current playback position, in seconds.
- [`tempoTrack`](avaudiosequencer/tempotrack.md) — The track that contains tempo information about the sequence.
- [`userInfo`](avaudiosequencer/userinfo.md) — A dictionary that contains metadata from a sequence.
- [`AVAudioSequencer.InfoDictionaryKey`](avaudiosequencer/infodictionarykey.md) — Constants that defines metadata keys for a sequencer.
- [`data(withSMPTEResolution:error:)`](avaudiosequencer/data(withsmpteresolution_error_)~95fcfe.md) — Gets a data object that contains the events from the sequence.
- [`AVMusicTimeStampEndOfTrack`](avmusictimestampendoftrack.md) — A timestamp you use to access all events in a music track through a beat range.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### MIDI sequencing and instruments

- [`AVAudioUnitSampler`](avaudiounitsampler.md) — An object that you configure with one or more instrument samples, based on Apple’s Sampler audio unit.
- [`AVMIDIEventListBlock`](avmidieventlistblock.md)
