---
title: "AVAudioSession.InterruptionType"
path: /documentation/avfaudio/avaudiosession/interruptiontype
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/interruptiontype
kind: enum
module: AVFAudio
platforms: "iOS 6.0+ (deprecated 27.0), iPadOS 6.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)"
---

# AVAudioSession.InterruptionType

*Enumeration*

Constants that describe the type of an audio interruption.

**Availability:** iOS 6.0+ (deprecated 27.0), iPadOS 6.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)

```swift
enum InterruptionType
```

## Mentioned in

- [Handling audio interruptions](../handling-audio-interruptions.md)

## Topics

### Creating an interruption type

- [`init(rawValue:)`](interruptiontype/init(rawvalue_)~856649.md) *(deprecated)*

### Identifying interruption types

- [`AVAudioSession.InterruptionType.began`](interruptiontype/began.md) — A type that indicates that the operating system began interrupting the audio session. *(deprecated)*
- [`AVAudioSession.InterruptionType.ended`](interruptiontype/ended.md) — A type that indicates that the operating system ended interrupting the audio session. *(deprecated)*

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### User info values

- [`AVAudioSession.InterruptionOptions`](interruptionoptions.md) — Constants that indicate the state of an audio session after an interruption. *(deprecated)*
- [`AVAudioSession.InterruptionReason`](interruptionreason.md) — Constants that define the reasons for an audio session interruption.
