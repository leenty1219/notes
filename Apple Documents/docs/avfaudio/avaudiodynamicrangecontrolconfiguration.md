---
title: "AVAudioDynamicRangeControlConfiguration"
path: /documentation/avfaudio/avaudiodynamicrangecontrolconfiguration
url: https://developer.apple.com/documentation/avfaudio/avaudiodynamicrangecontrolconfiguration
kind: enum
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVAudioDynamicRangeControlConfiguration

*Enumeration*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum AVAudioDynamicRangeControlConfiguration
```

## Topics

### Creating a configuration

- [`init(rawValue:)`](avaudiodynamicrangecontrolconfiguration/init(rawvalue_)~856649.md)

### Choosing a dynamic range profile

- [`AVAudioDynamicRangeControlConfiguration.capture`](avaudiodynamicrangecontrolconfiguration/capture.md)
- [`AVAudioDynamicRangeControlConfiguration.movie`](avaudiodynamicrangecontrolconfiguration/movie.md)
- [`AVAudioDynamicRangeControlConfiguration.music`](avaudiodynamicrangecontrolconfiguration/music.md)
- [`AVAudioDynamicRangeControlConfiguration.none`](avaudiodynamicrangecontrolconfiguration/none.md)
- [`AVAudioDynamicRangeControlConfiguration.speech`](avaudiodynamicrangecontrolconfiguration/speech.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Managing packet dependencies

- [`audioSyncPacketFrequency`](avaudioconverter/audiosyncpacketfrequency.md)
- [`contentSource`](avaudioconverter/contentsource.md)
- [`AVAudioContentSource`](avaudiocontentsource.md)
- [`dynamicRangeControlConfiguration`](avaudioconverter/dynamicrangecontrolconfiguration.md)
