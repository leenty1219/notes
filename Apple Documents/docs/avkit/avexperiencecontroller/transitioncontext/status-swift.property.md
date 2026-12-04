---
title: "status"
path: /documentation/avkit/avexperiencecontroller/transitioncontext/status-swift.property
url: https://developer.apple.com/documentation/avkit/avexperiencecontroller/transitioncontext/status-swift.property
kind: property
module: AVKit
platforms: "visionOS 2.0+"
---

# status

*Instance Property*

The status of the transition.

**Availability:** visionOS 2.0+

```swift
let status: AVExperienceController.TransitionContext.Status
```

## Discussion

Use this to update your application state based on the current state of the transition.

## See Also

### Inspecting the transition

- [`fromExperience`](fromexperience.md) — The experience of the `AVExperienceController` before the transition was initiated.
- [`toExperience`](toexperience.md) — The experience to which the `AVExperienceController` has been requested to transition to.
