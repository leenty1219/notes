---
title: "addTransition(operation:)"
path: /documentation/avkit/avexperiencecontroller/transitiongroup/addtransition(operation:)
url: https://developer.apple.com/documentation/avkit/avexperiencecontroller/transitiongroup/addtransition(operation:)
kind: method
module: AVKit
platforms: "visionOS 27.0+"
---

# addTransition(operation:)

*Instance Method*

Adds a transition to the group, suspending it until all transitions are ready to run together.

**Availability:** visionOS 27.0+

```swift
mutating func addTransition(operation: sending @escaping @isolated(any) () async -> ChildTransitionResult)
```

## Parameters

- `operation`: A closure that performs a transition and returns a result.

## Discussion

Call [`transition(to:)`](../transition(to_)~3c41b3.md) on an [`AVExperienceController`](../../avexperiencecontroller.md) within the operation closure. The transition suspends until all transitions have been added to the group, then perform together with the others.

[`withTransitionGroup(body:)`](../withtransitiongroup(body_)~7714e7.md) includes the value you return from the closure in the order transitions were added.

```swift
group.addTransition {
    await controller.transition(to: .multiview)
}
```
