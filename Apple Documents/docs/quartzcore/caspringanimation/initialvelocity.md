---
title: "initialVelocity"
path: /documentation/quartzcore/caspringanimation/initialvelocity
url: https://developer.apple.com/documentation/quartzcore/caspringanimation/initialvelocity
kind: property
module: Core Animation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+"
---

# initialVelocity

*Instance Property*

The initial velocity of the object attached to the spring.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+

```swift
var initialVelocity: CGFloat { get set }
```

## Discussion

Defaults to `0`, which represents an unmoving object. Negative values represent the object moving away from the spring attachment point, positive values represent the object moving towards the spring attachment point.

## See Also

### Configuring Physical Attributes

- [`damping`](damping.md) — Defines how the spring’s motion should be damped due to the forces of friction.
- [`mass`](mass.md) — The mass of the object attached to the end of the spring.
- [`settlingDuration`](settlingduration.md) — The estimated duration required for the spring system to be considered at rest.
- [`stiffness`](stiffness.md) — The spring stiffness coefficient.
