---
title: "AVExperienceController.TransitionContext.ReversedReason.transitionFailed"
path: /documentation/avkit/avexperiencecontroller/transitioncontext/reversedreason/transitionfailed
url: https://developer.apple.com/documentation/avkit/avexperiencecontroller/transitioncontext/reversedreason/transitionfailed
kind: case
module: AVKit
platforms: "visionOS 2.0+"
---

# AVExperienceController.TransitionContext.ReversedReason.transitionFailed

*Case*

A transition has failed.

**Availability:** visionOS 2.0+

```swift
case transitionFailed
```

## Discussion

This could fail due to changes in the system state after a transition is prepared.

## See Also

### Reasons

- [`AVExperienceController.TransitionContext.ReversedReason.invalidConfiguration`](invalidconfiguration.md) — A transition could not be completed because some required configuration was unavailable.
- [`AVExperienceController.TransitionContext.ReversedReason.invalidExperience`](invalidexperience.md) — A transition was attempted with an experience that cannot be transitioned to.
- [`AVExperienceController.TransitionContext.ReversedReason.transitionCancelled`](transitioncancelled.md) — A transition in progress has been cancelled.
- [`AVExperienceController.TransitionContext.ReversedReason.transitionInProgress`](transitioninprogress.md) — A transition was attempted while another transition was in progress.
