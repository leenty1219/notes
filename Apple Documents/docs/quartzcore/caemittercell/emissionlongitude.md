---
title: "emissionLongitude"
path: /documentation/quartzcore/caemittercell/emissionlongitude
url: https://developer.apple.com/documentation/quartzcore/caemittercell/emissionlongitude
kind: property
module: Core Animation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+"
---

# emissionLongitude

*Instance Property*

The longitudinal orientation of the emission angle. Animatable.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+

```swift
var emissionLongitude: CGFloat { get set }
```

## Discussion

The emission longitude is the orientation of the emission angle in the xy-plane. it is also often referred to as the azimuth.

The default value of this property is `0.0`.

## See Also

### Setting Emitter Cell Motion Attributes

- [`spin`](spin.md) — The rotational velocity, measured in radians per second, to apply to the cell. Animatable.
- [`spinRange`](spinrange.md) — The amount by which the spin of the cell can vary over its lifetime. Animatable.
- [`emissionLatitude`](emissionlatitude.md) — The latitudinal orientation of the emission angle. Animatable.
- [`emissionRange`](emissionrange.md) — The angle, in radians, defining a cone around the emission angle. Animatable.
