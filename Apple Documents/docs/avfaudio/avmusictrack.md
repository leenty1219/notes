---
title: "AVMusicTrack"
path: /documentation/avfaudio/avmusictrack
url: https://developer.apple.com/documentation/avfaudio/avmusictrack
kind: class
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+"
---

# AVMusicTrack

*Class*

A collection of music events that you can offset, set to a muted state, modify independently from other track events, and send to a specified destination.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+

```swift
class AVMusicTrack
```

## Topics

### Configuring music track properties

- [`isMuted`](avmusictrack/ismuted.md) — A Boolean value that indicates whether the track is in a muted state.
- [`isSoloed`](avmusictrack/issoloed.md) — A Boolean value that indicates whether the track is in a soloed state.
- [`offsetTime`](avmusictrack/offsettime.md) — The offset of the track’s start time, in beats.
- [`timeResolution`](avmusictrack/timeresolution.md) — The time resolution value for the sequence, in ticks (pulses) per quarter note.
- [`usesAutomatedParameters`](avmusictrack/usesautomatedparameters.md) — A Boolean value that indicates whether the track is an automation track.

### Configuring the track duration

- [`lengthInBeats`](avmusictrack/lengthinbeats.md) — The total duration of the track, in beats.
- [`lengthInSeconds`](avmusictrack/lengthinseconds.md) — The total duration of the track, in seconds.

### Configuring the track destinations

- [`destinationAudioUnit`](avmusictrack/destinationaudiounit.md) — The audio unit that receives the track’s events.
- [`destinationMIDIEndpoint`](avmusictrack/destinationmidiendpoint.md) — The MIDI endpoint you specify as the track’s target.

### Configuring the looping state

- [`isLoopingEnabled`](avmusictrack/isloopingenabled.md) — A Boolean value that indicates whether the track is in a looping state.
- [`loopRange`](avmusictrack/looprange.md) — The timestamp range for the loop, in beats.
- [`numberOfLoops`](avmusictrack/numberofloops.md) — The number of times the track’s loop repeats.

### Adding and clearing events

- [`addEvent(_:at:)`](avmusictrack/addevent(__at_)~940b5f.md) — Adds a music event to a track at the time you specify.
- [`moveEvents(in:by:)`](avmusictrack/moveevents(in_by_)~0e3ba9.md) — Moves the beat location of all events in the given beat range by the amount you specify.
- [`clearEvents(in:)`](avmusictrack/clearevents(in_)~53df73.md) — Removes all events in the given beat range from the music track.

### Cutting and copying events

- [`cutEvents(in:)`](avmusictrack/cutevents(in_)~1af069.md) — Splices all events in the beat range from the music track.
- [`copyEvents(in:from:insertAt:)`](avmusictrack/copyevents(in_from_insertat_)~bc75e0.md) — Copies the events from the source track and splices them into the current music track.
- [`copyAndMergeEvents(in:from:mergeAt:)`](avmusictrack/copyandmergeevents(in_from_mergeat_)~114588.md) — Copies the events from the source track and merges them into the current music track.

### Iterating over events

- [`enumerateEvents(in:using:)`](avmusictrack/enumerateevents(in_using_)~1cd828.md) — Iterates through the music events within the track.
- [`AVMusicEventEnumerationBlock`](avmusiceventenumerationblock.md) — A type you use to enumerate and remove music events, if necessary.

### Getting the end-of-track time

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

### Handling music tracks

- [`createAndAppendTrack()`](avaudiosequencer/createandappendtrack().md) — Creates a new music track and appends it to the sequencer’s list.
- [`reverseEvents()`](avaudiosequencer/reverseevents().md) — Reverses the order of all events in all music tracks, including the tempo track.
- [`removeTrack(_:)`](avaudiosequencer/removetrack(__)~a718e4.md) — Removes the music track from the sequencer.
- [`AVMusicTrackLoopCount`](avmusictrackloopcount.md) — Options that define the number of times a track loops.
