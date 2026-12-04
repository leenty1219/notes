---
title: "AVAudioQuality"
path: /documentation/avfaudio/avaudioquality
url: https://developer.apple.com/documentation/avfaudio/avaudioquality
kind: enum
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVAudioQuality

*Enumeration*

The values that specify the sample rate audio quality for encoding and conversion.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum AVAudioQuality
```

## Overview

You use this value with [`AVEncoderAudioQualityKey`](avencoderaudioqualitykey.md) and [`AVSampleRateConverterAudioQualityKey`](avsamplerateconverteraudioqualitykey.md).

## Topics

### Creating a quality level

- [`init(rawValue:)`](avaudioquality/init(rawvalue_)~856649.md)

### Choosing a quality level

- [`AVAudioQuality.min`](avaudioquality/min.md) — A value that represents a minimum audio quality for encoding and conversion.
- [`AVAudioQuality.low`](avaudioquality/low.md) — A value that represents a low audio quality for encoding and conversion.
- [`AVAudioQuality.medium`](avaudioquality/medium.md) — A value that represents a medium audio quality for encoding and conversion.
- [`AVAudioQuality.high`](avaudioquality/high.md) — A value that represents a high audio quality for encoding and conversion.
- [`AVAudioQuality.max`](avaudioquality/max.md) — A value that represents a maximum audio quality for encoding and conversion.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Encoder and processing settings

- [Sample rate conversion settings](sample-rate-conversion-settings.md) — The constants that define sample rate converter audio quality settings.
- [Encoder settings](encoder-settings.md) — The constants that define the audio encoder settings for the audio recorder class.
- [Time pitch algorithm settings](../avfoundation/time-pitch-algorithm-settings.md) — The constants that define the values for the time pitch algorithms.
