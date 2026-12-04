---
title: "AVAudioMixInputParametersTrackID"
path: /documentation/avfoundation/avaudiomixinputparameterstrackid
url: https://developer.apple.com/documentation/avfoundation/avaudiomixinputparameterstrackid
kind: enum
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# AVAudioMixInputParametersTrackID

*Enumeration*

Special value for the trackID property of AVAudioMixInputParameters.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
enum AVAudioMixInputParametersTrackID
```

## Topics

### Creating a track identifier

- [`init(rawValue:)`](avaudiomixinputparameterstrackid/init(rawvalue_)~856649.md)

### Track identifiers

- [`AVAudioMixInputParametersTrackID.mixID`](avaudiomixinputparameterstrackid/mixid.md) — Indicates that the specified input parameters should be applied to the mix of all audio tracks rather than to a single specific audio track. This is particularly useful for setting up volume ramps or an audio tap for streaming playback.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Mixing

- [`AVAudioMix`](avaudiomix.md) — An object that manages the input parameters for mixing audio tracks.
- [`AVAudioMixInputParameters`](avaudiomixinputparameters.md) — An object that represents the parameters that you apply when adding an audio track to a mix.
- [`AVMutableAudioMix`](avmutableaudiomix.md) — An object that manages the input parameters for mixing audio tracks.
- [`AVMutableAudioMixInputParameters`](avmutableaudiomixinputparameters.md) — The parameters you use when adding an audio track to a mix.
