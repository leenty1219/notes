---
title: "emissionRange"
path: /documentation/quartzcore/caemittercell/emissionrange
url: https://developer.apple.com/documentation/quartzcore/caemittercell/emissionrange
kind: property
module: Core Animation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+"
---

# emissionRange

*Instance Property*

The angle, in radians, defining a cone around the emission angle. Animatable.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+

```swift
var emissionRange: CGFloat { get set }
```

## Discussion

Cells are uniformly distributed across this cone.

The default value of this property is `0`.

## See Also

### Setting Emitter Cell Motion Attributes

- [`spin`](spin.md) — The rotational velocity, measured in radians per second, to apply to the cell. Animatable.
- [`spinRange`](spinrange.md) — The amount by which the spin of the cell can vary over its lifetime. Animatable.
- [`emissionLatitude`](emissionlatitude.md) — The latitudinal orientation of the emission angle. Animatable.
- [`emissionLongitude`](emissionlongitude.md) — The longitudinal orientation of the emission angle. Animatable.
