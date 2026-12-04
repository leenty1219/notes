---
title: "AVMusicSequenceLoadOptions"
path: /documentation/avfaudio/avmusicsequenceloadoptions
url: https://developer.apple.com/documentation/avfaudio/avmusicsequenceloadoptions
kind: struct
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVMusicSequenceLoadOptions

*Structure*

A structure that defines whether data on different MIDI channels map to multiple tracks, or whether the framework preserves the tracks as they are.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct AVMusicSequenceLoadOptions
```

## Topics

### Creating a load option

- [`init(rawValue:)`](avmusicsequenceloadoptions/init(rawvalue_)~856649.md) — Creates a new instance with the raw value you specify.

### Getting standard load options

- [`smf_ChannelsToTracks`](avmusicsequenceloadoptions/smf_channelstotracks.md) — An option that represents data on different MIDI channels mapped to multiple tracks.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Managing sequence load options

- [`load(from:options:)`](avaudiosequencer/load(from_options_)-8o58w~1c069e.md) — Parses the data and adds its events to the sequence.
- [`load(from:options:)`](avaudiosequencer/load(from_options_)-9kb6m~572d16.md) — Loads the file the URL references and adds the events to the sequence.
