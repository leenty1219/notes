---
title: "AVExperienceController.TransitionContext.ReversedReason.transitionCancelled"
path: /documentation/avkit/avexperiencecontroller/transitioncontext/reversedreason/transitioncancelled
url: https://developer.apple.com/documentation/avkit/avexperiencecontroller/transitioncontext/reversedreason/transitioncancelled
kind: case
module: AVKit
platforms: "visionOS 2.0+"
---

# AVExperienceController.TransitionContext.ReversedReason.transitionCancelled

*Case*

A transition in progress has been cancelled.

**Availability:** visionOS 2.0+

```swift
case transitionCancelled
```

## Discussion

This can happen due to user interaction or some other system event.

## See Also

### Reasons

- [`AVExperienceController.TransitionContext.ReversedReason.invalidConfiguration`](invalidconfiguration.md) — A transition could not be completed because some required configuration was unavailable.
- [`AVExperienceController.TransitionContext.ReversedReason.invalidExperience`](invalidexperience.md) — A transition was attempted with an experience that cannot be transitioned to.
- [`AVExperienceController.TransitionContext.ReversedReason.transitionFailed`](transitionfailed.md) — A transition has failed.
- [`AVExperienceController.TransitionContext.ReversedReason.transitionInProgress`](transitioninprogress.md) — A transition was attempted while another transition was in progress.
