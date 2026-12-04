---
title: "AVExperienceController.TransitionContext.ReversedReason.transitionInProgress"
path: /documentation/avkit/avexperiencecontroller/transitioncontext/reversedreason/transitioninprogress
url: https://developer.apple.com/documentation/avkit/avexperiencecontroller/transitioncontext/reversedreason/transitioninprogress
kind: case
module: AVKit
platforms: "visionOS 2.0+"
---

# AVExperienceController.TransitionContext.ReversedReason.transitionInProgress

*Case*

A transition was attempted while another transition was in progress.

**Availability:** visionOS 2.0+

```swift
case transitionInProgress
```

## Discussion

Possible response is to try again after the transition completes.

## See Also

### Reasons

- [`AVExperienceController.TransitionContext.ReversedReason.invalidConfiguration`](invalidconfiguration.md) — A transition could not be completed because some required configuration was unavailable.
- [`AVExperienceController.TransitionContext.ReversedReason.invalidExperience`](invalidexperience.md) — A transition was attempted with an experience that cannot be transitioned to.
- [`AVExperienceController.TransitionContext.ReversedReason.transitionCancelled`](transitioncancelled.md) — A transition in progress has been cancelled.
- [`AVExperienceController.TransitionContext.ReversedReason.transitionFailed`](transitionfailed.md) — A transition has failed.
