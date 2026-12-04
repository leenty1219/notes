---
title: "didBecomeInactiveNotification"
path: /documentation/avfaudio/avaudiosession/didbecomeinactivenotification
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/didbecomeinactivenotification
kind: property
module: AVFAudio
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# didBecomeInactiveNotification

*Type Property*

Notification sent when the audio session becomes inactive.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
class let didBecomeInactiveNotification: NSNotification.Name
```

## Mentioned in

- [Handling audio interruptions](../handling-audio-interruptions.md)

## Discussion

The userInfo dictionary contains an [`AVAudioSession.DeactivationContext`](deactivationcontext.md) object accessible via [`deactivationContextKey`](deactivationcontextkey.md).

## See Also

### Observing activation lifecycle

- [`didBecomeActiveNotification`](didbecomeactivenotification.md) — Notification sent when the audio session becomes active.
- [`resumptionRecommendationNotification`](resumptionrecommendationnotification.md) — Notification sent when the system provides a resumption recommendation.
- [`deactivationContextKey`](deactivationcontextkey.md) — Keys for [`didBecomeInactiveNotification`](didbecomeinactivenotification.md) Value is an [`AVAudioSession.DeactivationContext`](deactivationcontext.md) object describing the deactivation.
- [`resumptionContextKey`](resumptioncontextkey.md) — Keys for [`resumptionRecommendationNotification`](resumptionrecommendationnotification.md) Value is an [`AVAudioSession.ResumptionContext`](resumptioncontext.md) describing the resumption recommendation.
