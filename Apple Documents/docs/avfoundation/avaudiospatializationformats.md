---
title: "AVAudioSpatializationFormats"
path: /documentation/avfoundation/avaudiospatializationformats
url: https://developer.apple.com/documentation/avfoundation/avaudiospatializationformats
kind: struct
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVAudioSpatializationFormats

*Structure*

A structure that defines the spatialization formats that a player item supports.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct AVAudioSpatializationFormats
```

## Topics

### Spatialization formats

- [`monoAndStereo`](avaudiospatializationformats/monoandstereo.md) — A value that indicates the player item only supports mono and stereo layouts for audio spatialization.
- [`multichannel`](avaudiospatializationformats/multichannel.md) — A value that indicates the player item only supports multichannel layouts for audio spatialization.
- [`monoStereoAndMultichannel`](avaudiospatializationformats/monostereoandmultichannel.md) — A value that indicates the player item supports mono, stereo, and multichannel layouts for audio spatialization.

### Initializers

- [`init(rawValue:)`](avaudiospatializationformats/init(rawvalue_)~856649.md) — Initializes a format with a string value.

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

### Configuring audio

- [`audioMix`](avplayeritem/audiomix.md) — The audio mix parameters to be applied during playback.
- [`audioTimePitchAlgorithm`](avplayeritem/audiotimepitchalgorithm.md) — The processing algorithm used to manage audio pitch for scaled audio edits.
- [`allowedAudioSpatializationFormats`](avplayeritem/allowedaudiospatializationformats.md) — The source audio channel layouts the player item supports for spatialization.
- [`isAudioSpatializationAllowed`](avplayeritem/isaudiospatializationallowed.md) — A Boolean value that indicates whether the player item allows spatialized audio playback. *(deprecated)*
