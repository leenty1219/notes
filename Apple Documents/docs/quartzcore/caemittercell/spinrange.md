---
title: "spinRange"
path: /documentation/quartzcore/caemittercell/spinrange
url: https://developer.apple.com/documentation/quartzcore/caemittercell/spinrange
kind: property
module: Core Animation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+"
---

# spinRange

*Instance Property*

The amount by which the spin of the cell can vary over its lifetime. Animatable.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+

```swift
var spinRange: CGFloat { get set }
```

## Discussion

The range specifies the mean amount the [`spin`](spin.md) value can vary over the cell’s lifetime.

The default value of this property is `0.0`.

## See Also

### Setting Emitter Cell Motion Attributes

- [`spin`](spin.md) — The rotational velocity, measured in radians per second, to apply to the cell. Animatable.
- [`emissionLatitude`](emissionlatitude.md) — The latitudinal orientation of the emission angle. Animatable.
- [`emissionLongitude`](emissionlongitude.md) — The longitudinal orientation of the emission angle. Animatable.
- [`emissionRange`](emissionrange.md) — The angle, in radians, defining a cone around the emission angle. Animatable.
