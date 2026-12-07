---
title: "experienceController(_:didChangeTransitionContext:)"
path: /documentation/avkit/avexperiencecontroller/delegate-swift.protocol/experiencecontroller(_:didchangetransitioncontext:)
url: https://developer.apple.com/documentation/avkit/avexperiencecontroller/delegate-swift.protocol/experiencecontroller(_:didchangetransitioncontext:)
kind: method
module: AVKit
platforms: "visionOS 2.0+"
---

# experienceController(_:didChangeTransitionContext:)

*Instance Method*

Tells the delegate when the transition context changes during a transition.

**Availability:** visionOS 2.0+

```swift
@MainActor func experienceController(_ controller: AVExperienceController, didChangeTransitionContext context: AVExperienceController.TransitionContext)
```

## Parameters

- `controller`: The experience controller.
- `context`: An structure that contains information about the transition.

## Discussion

Implement this method to track the transition between experiences.

## See Also

### Responding to experience changes

- [`experienceController(_:didChangeAvailableExperiences:)`](experiencecontroller(__didchangeavailableexperiences_)~917b27.md) — Tells the delegate when the available experiences change.
- [`experienceController(_:prepareForTransitionUsing:)`](experiencecontroller(__preparefortransitionusing_)~2e9b09.md) — Tells the delegate that the system is preparing for a transition.
- [`AVExperienceController.TransitionContext`](../transitioncontext.md) — The state of the transition that the system provides to the delegate object.
