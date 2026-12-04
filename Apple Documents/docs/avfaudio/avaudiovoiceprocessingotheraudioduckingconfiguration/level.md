---
title: "AVAudioVoiceProcessingOtherAudioDuckingConfiguration.Level"
path: /documentation/avfaudio/avaudiovoiceprocessingotheraudioduckingconfiguration/level
url: https://developer.apple.com/documentation/avfaudio/avaudiovoiceprocessingotheraudioduckingconfiguration/level
kind: enum
module: AVFAudio
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# AVAudioVoiceProcessingOtherAudioDuckingConfiguration.Level

*Enumeration*

Constants that define the supported ducking levels.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
enum Level
```

## Topics

### Creating a ducking level

- [`init(rawValue:)`](level/init(rawvalue_)~856649.md)

### Choosing a ducking level

- [`AVAudioVoiceProcessingOtherAudioDuckingConfiguration.Level.default`](level/default.md) — The default ducking level for typical voice chat.
- [`AVAudioVoiceProcessingOtherAudioDuckingConfiguration.Level.max`](level/max.md) — Applies maximum ducking to other audio.
- [`AVAudioVoiceProcessingOtherAudioDuckingConfiguration.Level.mid`](level/mid.md) — Applies medium ducking to other audio.
- [`AVAudioVoiceProcessingOtherAudioDuckingConfiguration.Level.min`](level/min.md) — Applies minimum ducking to other audio.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring ducking

- [`enableAdvancedDucking`](enableadvancedducking.md) — Enables advanced ducking which ducks other audio based on the presence of voice activity from local and remote chat participants.
- [`duckingLevel`](duckinglevel.md) — The ducking level of other audio.
