---
title: "AVAudioSession.DeactivationSource"
path: /documentation/avfaudio/avaudiosession/deactivationsource
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/deactivationsource
kind: enum
module: AVFAudio
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# AVAudioSession.DeactivationSource

*Enumeration*

The source of the audio session deactivation.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
enum DeactivationSource
```

## Topics

### Creating a deactivation source

- [`init(rawValue:)`](deactivationsource/init(rawvalue_)~856649.md)

### Getting the source

- [`AVAudioSession.DeactivationSource.app`](deactivationsource/app.md)
- [`AVAudioSession.DeactivationSource.system`](deactivationsource/system.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting activation context details

- [`AVAudioSession.DeactivationContext`](deactivationcontext.md) — An object that describes why and how the audio session deactivated.
- [`AVAudioSession.InterruptionContext`](interruptioncontext.md) — An object that provides context about an audio session interruption.
- [`AVAudioSession.ResumptionContext`](resumptioncontext.md) — An object that provides context when resumption becomes available.
- [`AVAudioSession.ResumptionRecommendation`](resumptionrecommendation.md) — The system’s recommendation on whether to resume playback.
