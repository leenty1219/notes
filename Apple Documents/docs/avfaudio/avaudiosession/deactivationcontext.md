---
title: "AVAudioSession.DeactivationContext"
path: /documentation/avfaudio/avaudiosession/deactivationcontext
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/deactivationcontext
kind: class
module: AVFAudio
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# AVAudioSession.DeactivationContext

*Class*

An object that describes why and how the audio session deactivated.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
class DeactivationContext
```

## Mentioned in

- [Handling audio interruptions](../handling-audio-interruptions.md)

## Topics

### Getting the deactivation details

- [`source`](deactivationcontext/source.md) — The source of the audio session deactivation.
- [`interruptionContext`](deactivationcontext/interruptioncontext.md) — Context about the interruption that caused deactivation.

## Relationships

### Inherits From

- [`NSObject`](../../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting activation context details

- [`AVAudioSession.DeactivationSource`](deactivationsource.md) — The source of the audio session deactivation.
- [`AVAudioSession.InterruptionContext`](interruptioncontext.md) — An object that provides context about an audio session interruption.
- [`AVAudioSession.ResumptionContext`](resumptioncontext.md) — An object that provides context when resumption becomes available.
- [`AVAudioSession.ResumptionRecommendation`](resumptionrecommendation.md) — The system’s recommendation on whether to resume playback.
