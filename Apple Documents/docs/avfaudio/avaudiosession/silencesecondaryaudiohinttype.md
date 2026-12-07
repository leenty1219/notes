---
title: "AVAudioSession.SilenceSecondaryAudioHintType"
path: /documentation/avfaudio/avaudiosession/silencesecondaryaudiohinttype
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/silencesecondaryaudiohinttype
kind: enum
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS"
---

# AVAudioSession.SilenceSecondaryAudioHintType

*Enumeration*

Constants that indicate whether optional secondary audio muting should begin or end.

**Availability:** iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS

```swift
enum SilenceSecondaryAudioHintType
```

## Topics

### Creating a hint type

- [`init(rawValue:)`](silencesecondaryaudiohinttype/init(rawvalue_)~856649.md)

### Identifying hint types

- [`AVAudioSession.SilenceSecondaryAudioHintType.begin`](silencesecondaryaudiohinttype/begin.md) — A value that indicates that another application’s primary audio has started.
- [`AVAudioSession.SilenceSecondaryAudioHintType.end`](silencesecondaryaudiohinttype/end.md) — A value that indicates that another application’s primary audio has stopped.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
