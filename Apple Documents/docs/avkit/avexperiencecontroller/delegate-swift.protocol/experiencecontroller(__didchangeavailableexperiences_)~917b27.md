---
title: "experienceController(_:didChangeAvailableExperiences:)"
path: /documentation/avkit/avexperiencecontroller/delegate-swift.protocol/experiencecontroller(_:didchangeavailableexperiences:)
url: https://developer.apple.com/documentation/avkit/avexperiencecontroller/delegate-swift.protocol/experiencecontroller(_:didchangeavailableexperiences:)
kind: method
module: AVKit
platforms: "visionOS 2.0+"
---

# experienceController(_:didChangeAvailableExperiences:)

*Instance Method*

Tells the delegate when the available experiences change.

**Availability:** visionOS 2.0+

```swift
@MainActor func experienceController(_ controller: AVExperienceController, didChangeAvailableExperiences availableExperiences: AVExperienceController.Experiences)
```

## Parameters

- `controller`: The experience controller.
- `availableExperiences`: The current value of [`availableExperiences`](../availableexperiences.md).

## Discussion

Use this callback to hide or show interface elements based on which experiences are possible.

## See Also

### Responding to experience changes

- [`experienceController(_:prepareForTransitionUsing:)`](experiencecontroller(__preparefortransitionusing_)~2e9b09.md) — Tells the delegate that the system is preparing for a transition.
- [`experienceController(_:didChangeTransitionContext:)`](experiencecontroller(__didchangetransitioncontext_)~3515a1.md) — Tells the delegate when the transition context changes during a transition.
- [`AVExperienceController.TransitionContext`](../transitioncontext.md) — The state of the transition that the system provides to the delegate object.
