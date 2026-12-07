---
title: "AVExperienceController.TransitionContext.ReversedReason.invalidConfiguration"
path: /documentation/avkit/avexperiencecontroller/transitioncontext/reversedreason/invalidconfiguration
url: https://developer.apple.com/documentation/avkit/avexperiencecontroller/transitioncontext/reversedreason/invalidconfiguration
kind: case
module: AVKit
platforms: "visionOS 2.0+"
---

# AVExperienceController.TransitionContext.ReversedReason.invalidConfiguration

*Case*

A transition could not be completed because some required configuration was unavailable.

**Availability:** visionOS 2.0+

```swift
case invalidConfiguration
```

## Discussion

This can happen if AVPlayerViewController has been freed.

## See Also

### Reasons

- [`AVExperienceController.TransitionContext.ReversedReason.invalidExperience`](invalidexperience.md) — A transition was attempted with an experience that cannot be transitioned to.
- [`AVExperienceController.TransitionContext.ReversedReason.transitionCancelled`](transitioncancelled.md) — A transition in progress has been cancelled.
- [`AVExperienceController.TransitionContext.ReversedReason.transitionFailed`](transitionfailed.md) — A transition has failed.
- [`AVExperienceController.TransitionContext.ReversedReason.transitionInProgress`](transitioninprogress.md) — A transition was attempted while another transition was in progress.
