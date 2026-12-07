---
title: "resumptionContextKey"
path: /documentation/avfaudio/avaudiosession/resumptioncontextkey
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/resumptioncontextkey
kind: property
module: AVFAudio
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# resumptionContextKey

*Type Property*

Keys for [`resumptionRecommendationNotification`](resumptionrecommendationnotification.md) Value is an [`AVAudioSession.ResumptionContext`](resumptioncontext.md) describing the resumption recommendation.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
class let resumptionContextKey: String
```

## Mentioned in

- [Handling audio interruptions](../handling-audio-interruptions.md)

## See Also

### Observing activation lifecycle

- [`didBecomeActiveNotification`](didbecomeactivenotification.md) — Notification sent when the audio session becomes active.
- [`didBecomeInactiveNotification`](didbecomeinactivenotification.md) — Notification sent when the audio session becomes inactive.
- [`resumptionRecommendationNotification`](resumptionrecommendationnotification.md) — Notification sent when the system provides a resumption recommendation.
- [`deactivationContextKey`](deactivationcontextkey.md) — Keys for [`didBecomeInactiveNotification`](didbecomeinactivenotification.md) Value is an [`AVAudioSession.DeactivationContext`](deactivationcontext.md) object describing the deactivation.
