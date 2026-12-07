---
title: "transition(to:)"
path: /documentation/avkit/avexperiencecontroller/transition(to:)
url: https://developer.apple.com/documentation/avkit/avexperiencecontroller/transition(to:)
kind: method
module: AVKit
platforms: "visionOS 2.0+"
---

# transition(to:)

*Instance Method*

Transitions the video to a different experience.

**Availability:** visionOS 2.0+

```swift
@discardableResult @MainActor final func transition(to toExperience: AVExperienceController.Experience) async -> AVExperienceController.TransitionContext.TransitionResult
```

## Parameters

- `toExperience`: The experience to transition to.

## Return Value

A transition result.

## Discussion

Call this method to transition to a different experience such as [`AVExperienceController.Experience.expanded`](experience-swift.enum/expanded.md). When you initiate a transition, the system calls the experience controller’s delegate methods so your app can respond to experience changes.

You determine the success of a transition by evaluating the [`AVExperienceController.TransitionContext.TransitionResult`](transitioncontext/transitionresult.md) this method returns. A transition result of [`AVExperienceController.TransitionContext.TransitionResult.completed`](transitioncontext/transitionresult/completed.md) indicates a successful transition, in which case the system updates the [`experience`](experience-swift.property.md) property to the new experience. A transition result of [`AVExperienceController.TransitionContext.TransitionResult.reversed(reason:)`](transitioncontext/transitionresult/reversed(reason_)~37b2fd.md) indicates a failed transition. Evaluate the result’s [`AVExperienceController.TransitionContext.ReversedReason`](transitioncontext/reversedreason.md) to determine why the transition failed. A failure that occurs before the transition begins results in the system not invoking any delegate callback methods. If the failure happens after the callback to  [`experienceController(_:prepareForTransitionUsing:)`](delegate-swift.protocol/experiencecontroller(__preparefortransitionusing_)~2e9b09.md) occurs, the transition context changes to [`AVExperienceController.TransitionContext.Status.finished(result:)`](transitioncontext/status-swift.enum/finished(result_)~06977e.md).

## See Also

### Transitioning experiences

- [`AVExperienceController.TransitionGroup`](transitiongroup.md) — A group of experience transitions that prepare concurrently and run simultaneously as a single visual transition.
- [`withTransitionGroup(body:)`](withtransitiongroup(body_)~7714e7.md) — Coordinates multiple experience transitions to perform together as a single visual transition.
