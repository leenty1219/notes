---
title: "AVExperienceController.TransitionGroup"
path: /documentation/avkit/avexperiencecontroller/transitiongroup
url: https://developer.apple.com/documentation/avkit/avexperiencecontroller/transitiongroup
kind: struct
module: AVKit
platforms: "visionOS 27.0+"
---

# AVExperienceController.TransitionGroup

*Structure*

A group of experience transitions that prepare concurrently and run simultaneously as a single visual transition.

**Availability:** visionOS 27.0+

```swift
struct TransitionGroup<ChildTransitionResult> where ChildTransitionResult : Sendable
```

## Overview

Use [`withTransitionGroup(body:)`](withtransitiongroup(body_)~7714e7.md) to create a transition group. Add transitions using [`addTransition(operation:)`](transitiongroup/addtransition(operation_)~b73973.md), and they perform together once all have been added and prepared.

Transitions in a group prepare concurrently, then perform their animations simultaneously, creating a single cohesive visual transition. Each transition completes with its own result, allowing you to handle individual successes and failures.

## Handle Failures

Individual transitions may fail during preparation or execution without affecting other transitions in the group.

## Topics

### Adding transitions

- [`addTransition(operation:)`](transitiongroup/addtransition(operation_)~b73973.md) — Adds a transition to the group, suspending it until all transitions are ready to run together.

## See Also

### Transitioning experiences

- [`withTransitionGroup(body:)`](withtransitiongroup(body_)~7714e7.md) — Coordinates multiple experience transitions to perform together as a single visual transition.
- [`transition(to:)`](transition(to_)~3c41b3.md) — Transitions the video to a different experience.
