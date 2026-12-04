---
title: "AVExperienceController.Delegate"
path: /documentation/avkit/avexperiencecontroller/delegate-swift.protocol
url: https://developer.apple.com/documentation/avkit/avexperiencecontroller/delegate-swift.protocol
kind: protocol
module: AVKit
platforms: "visionOS 2.0+"
---

# AVExperienceController.Delegate

*Protocol*

A protocol that defines the methods to implement to respond to experience changes.

**Availability:** visionOS 2.0+

```swift
@MainActor protocol Delegate : AnyObject
```

## Overview

Use this delegate to be aware of transitions and to update an app’s state based on those changes.

## Topics

### Responding to experience changes

- [`experienceController(_:didChangeAvailableExperiences:)`](delegate-swift.protocol/experiencecontroller(__didchangeavailableexperiences_)~917b27.md) — Tells the delegate when the available experiences change.
- [`experienceController(_:prepareForTransitionUsing:)`](delegate-swift.protocol/experiencecontroller(__preparefortransitionusing_)~2e9b09.md) — Tells the delegate that the system is preparing for a transition.
- [`experienceController(_:didChangeTransitionContext:)`](delegate-swift.protocol/experiencecontroller(__didchangetransitioncontext_)~3515a1.md) — Tells the delegate when the transition context changes during a transition.
- [`AVExperienceController.TransitionContext`](transitioncontext.md) — The state of the transition that the system provides to the delegate object.

## See Also

### Configuring a delegate

- [`delegate`](delegate-swift.property.md) — A delegate object for the experience controller.
