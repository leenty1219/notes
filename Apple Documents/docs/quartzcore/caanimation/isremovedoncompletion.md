---
title: "isRemovedOnCompletion"
path: /documentation/quartzcore/caanimation/isremovedoncompletion
url: https://developer.apple.com/documentation/quartzcore/caanimation/isremovedoncompletion
kind: property
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# isRemovedOnCompletion

*Instance Property*

Determines if the animation is removed from the target layer’s animations upon completion.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
var isRemovedOnCompletion: Bool { get set }
```

## Discussion

When [`true`](../../swift/true.md), the animation is removed from the target layer’s animations once its active duration has passed. Defaults to [`true`](../../swift/true.md).

## See Also

### Animation Attributes

- [`timingFunction`](timingfunction.md) — An optional timing function defining the pacing of the animation.
