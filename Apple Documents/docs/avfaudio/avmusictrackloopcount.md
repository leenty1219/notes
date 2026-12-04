---
title: "AVMusicTrackLoopCount"
path: /documentation/avfaudio/avmusictrackloopcount
url: https://developer.apple.com/documentation/avfaudio/avmusictrackloopcount
kind: enum
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# AVMusicTrackLoopCount

*Enumeration*

Options that define the number of times a track loops.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
enum AVMusicTrackLoopCount
```

## Topics

### Creating a loop count

- [`init(rawValue:)`](avmusictrackloopcount/init(rawvalue_)~856649.md)

### Looping indefinitely

- [`AVMusicTrackLoopCount.forever`](avmusictrackloopcount/forever.md) — A track that loops forever.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Handling music tracks

- [`AVMusicTrack`](avmusictrack.md) — A collection of music events that you can offset, set to a muted state, modify independently from other track events, and send to a specified destination.
- [`createAndAppendTrack()`](avaudiosequencer/createandappendtrack().md) — Creates a new music track and appends it to the sequencer’s list.
- [`reverseEvents()`](avaudiosequencer/reverseevents().md) — Reverses the order of all events in all music tracks, including the tempo track.
- [`removeTrack(_:)`](avaudiosequencer/removetrack(__)~a718e4.md) — Removes the music track from the sequencer.
