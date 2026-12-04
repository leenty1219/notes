---
title: "AVAudioTimePitchAlgorithm"
path: /documentation/avfoundation/avaudiotimepitchalgorithm
url: https://developer.apple.com/documentation/avfoundation/avaudiotimepitchalgorithm
kind: struct
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVAudioTimePitchAlgorithm

*Structure*

An algorithm used to set the audio pitch as the rate changes.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct AVAudioTimePitchAlgorithm
```

## Topics

### Type properties

- [`lowQualityZeroLatency`](avaudiotimepitchalgorithm/lowqualityzerolatency.md) — A low-quality and very low computationally intensive pitch algorithm. *(deprecated)*
- [`spectral`](avaudiotimepitchalgorithm/spectral.md) — A highest-quality time pitch algorithm that’s suitable for music.
- [`timeDomain`](avaudiotimepitchalgorithm/timedomain.md) — A modest quality time pitch algorithm that’s suitable for voice.
- [`varispeed`](avaudiotimepitchalgorithm/varispeed.md) — A high-quality time pitch algorithm that doesn’t perform pitch correction.

### Initializers

- [`init(rawValue:)`](avaudiotimepitchalgorithm/init(rawvalue_)~856649.md) — Creates a new time pitch algorithm with a string.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting the time pitch algorithm setting

- [`audioTimePitchAlgorithm`](avaudiomixinputparameters/audiotimepitchalgorithm.md) — The processing algorithm used to manage audio pitch for scaled audio edits.
