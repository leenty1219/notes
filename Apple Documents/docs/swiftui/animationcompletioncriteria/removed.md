---
title: "removed"
path: /documentation/swiftui/animationcompletioncriteria/removed
url: https://developer.apple.com/documentation/swiftui/animationcompletioncriteria/removed
kind: property
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# removed

*Type Property*

The entire animation is finished and will now be removed.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
static let removed: AnimationCompletionCriteria
```

## Discussion

If a subsequent change occurs that creates additional animations on properties with `removed` completion callbacks registered, then those callbacks will only fire when *all* of the created animations are complete.

## See Also

### Getting the completion criteria

- [`logicallyComplete`](logicallycomplete.md) — The animation has logically completed, but may still be in its long tail.
