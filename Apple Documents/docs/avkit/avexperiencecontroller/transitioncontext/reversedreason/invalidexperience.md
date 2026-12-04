---
title: "AVExperienceController.TransitionContext.ReversedReason.invalidExperience"
path: /documentation/avkit/avexperiencecontroller/transitioncontext/reversedreason/invalidexperience
url: https://developer.apple.com/documentation/avkit/avexperiencecontroller/transitioncontext/reversedreason/invalidexperience
kind: case
module: AVKit
platforms: "visionOS 2.0+"
---

# AVExperienceController.TransitionContext.ReversedReason.invalidExperience

*Case*

A transition was attempted with an experience that cannot be transitioned to.

**Availability:** visionOS 2.0+

```swift
case invalidExperience
```

## Discussion

Possible response is to consult `AVExperienceController.experience` and `AVExperienceController.availableExperiences` to choose a different experience to transition to.

## See Also

### Reasons

- [`AVExperienceController.TransitionContext.ReversedReason.invalidConfiguration`](invalidconfiguration.md) — A transition could not be completed because some required configuration was unavailable.
- [`AVExperienceController.TransitionContext.ReversedReason.transitionCancelled`](transitioncancelled.md) — A transition in progress has been cancelled.
- [`AVExperienceController.TransitionContext.ReversedReason.transitionFailed`](transitionfailed.md) — A transition has failed.
- [`AVExperienceController.TransitionContext.ReversedReason.transitionInProgress`](transitioninprogress.md) — A transition was attempted while another transition was in progress.
