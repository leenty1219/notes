---
title: "logicallyComplete"
path: /documentation/swiftui/animationcompletioncriteria/logicallycomplete
url: https://developer.apple.com/documentation/swiftui/animationcompletioncriteria/logicallycomplete
kind: property
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# logicallyComplete

*Type Property*

The animation has logically completed, but may still be in its long tail.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
static let logicallyComplete: AnimationCompletionCriteria
```

## Discussion

If a subsequent change occurs that creates additional animations on properties with `logicallyComplete` completion callbacks registered, then those callbacks will fire when the animations from the change that they were registered with logically complete, ignoring the new animations.

## See Also

### Getting the completion criteria

- [`removed`](removed.md) — The entire animation is finished and will now be removed.
