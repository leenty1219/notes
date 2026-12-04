---
title: "AVAudioSession.ResumptionRecommendation"
path: /documentation/avfaudio/avaudiosession/resumptionrecommendation
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/resumptionrecommendation
kind: enum
module: AVFAudio
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# AVAudioSession.ResumptionRecommendation

*Enumeration*

The system’s recommendation on whether to resume playback.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
enum ResumptionRecommendation
```

## Topics

### Creating a resumption recommendation

- [`init(rawValue:)`](resumptionrecommendation/init(rawvalue_)~856649.md)

### Getting the recommendation

- [`AVAudioSession.ResumptionRecommendation.shouldResume`](resumptionrecommendation/shouldresume.md)
- [`AVAudioSession.ResumptionRecommendation.shouldNotResume`](resumptionrecommendation/shouldnotresume.md)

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
- [`AVAudioSession.DeactivationSource`](deactivationsource.md) — The source of the audio session deactivation.
- [`AVAudioSession.InterruptionContext`](interruptioncontext.md) — An object that provides context about an audio session interruption.
- [`AVAudioSession.ResumptionContext`](resumptioncontext.md) — An object that provides context when resumption becomes available.
