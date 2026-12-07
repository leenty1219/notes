---
title: "AVAudioSession.InterruptionOptions"
path: /documentation/avfaudio/avaudiosession/interruptionoptions
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/interruptionoptions
kind: struct
module: AVFAudio
platforms: "iOS 6.0+ (deprecated 27.0), iPadOS 6.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)"
---

# AVAudioSession.InterruptionOptions

*Structure*

Constants that indicate the state of an audio session after an interruption.

**Availability:** iOS 6.0+ (deprecated 27.0), iPadOS 6.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)

```swift
struct InterruptionOptions
```

## Mentioned in

- [Handling audio interruptions](../handling-audio-interruptions.md)

## Topics

### Creating an interruption option

- [`init(rawValue:)`](interruptionoptions/init(rawvalue_)~856649.md) — Creates a new instance with the raw value you specify. *(deprecated)*

### Getting standard interruption options

- [`shouldResume`](interruptionoptions/shouldresume.md) — An option that indicates the interruption by another audio session has ended and the app can resume its audio session. *(deprecated)*

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### User info values

- [`AVAudioSession.InterruptionType`](interruptiontype.md) — Constants that describe the type of an audio interruption. *(deprecated)*
- [`AVAudioSession.InterruptionReason`](interruptionreason.md) — Constants that define the reasons for an audio session interruption.
