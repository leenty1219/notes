---
title: "AVAudioSession.ResumptionRecommendationMessage"
path: /documentation/avfaudio/avaudiosession/resumptionrecommendationmessage
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/resumptionrecommendationmessage
kind: struct
module: AVFAudio
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# AVAudioSession.ResumptionRecommendationMessage

*Structure*

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
struct ResumptionRecommendationMessage
```

## Topics

### Getting the recommendation

- [`recommendation`](resumptionrecommendationmessage/recommendation.md)

## Relationships

### Conforms To

- [`NotificationCenter.MainActorMessage`](../../foundation/notificationcenter/mainactormessage.md) — A protocol for creating types that you can post to a notification center and bind to the main actor.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Handling activation messages

- [`AVAudioSession.DidBecomeActiveMessage`](didbecomeactivemessage.md)
- [`AVAudioSession.DidBecomeInactiveMessage`](didbecomeinactivemessage.md)
- [`AVAudioSession.DeactivationResult`](deactivationresult.md) — Type-safe representation of audio session deactivation results.
