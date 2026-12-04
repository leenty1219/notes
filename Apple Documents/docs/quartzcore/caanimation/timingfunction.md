---
title: "timingFunction"
path: /documentation/quartzcore/caanimation/timingfunction
url: https://developer.apple.com/documentation/quartzcore/caanimation/timingfunction
kind: property
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# timingFunction

*Instance Property*

An optional timing function defining the pacing of the animation.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
var timingFunction: CAMediaTimingFunction? { get set }
```

## Discussion

Defaults to `nil`, indicating linear pacing.

## See Also

### Animation Attributes

- [`isRemovedOnCompletion`](isremovedoncompletion.md) — Determines if the animation is removed from the target layer’s animations upon completion.
