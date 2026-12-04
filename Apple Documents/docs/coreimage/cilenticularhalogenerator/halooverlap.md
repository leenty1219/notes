---
title: "haloOverlap"
path: /documentation/coreimage/cilenticularhalogenerator/halooverlap
url: https://developer.apple.com/documentation/coreimage/cilenticularhalogenerator/halooverlap
kind: property
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# haloOverlap

*Instance Property*

The separation of colors in the halo.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
var haloOverlap: Float { get set }
```

## Discussion

A value of `0` means the halo colors don’t overlap. A value of `1` means the halo colors fully overlap, creating a white halo.

## See Also

### Instance Properties

- [`center`](center.md) — The x and y position to use as the center of the halo.
- [`color`](color.md) — The color of the halo.
- [`haloRadius`](haloradius.md) — The radius of the halo.
- [`haloWidth`](halowidth.md) — The width of the halo, from its inner radius to its outer radius.
- [`striationContrast`](striationcontrast.md) — The contrast of the halo colors.
- [`striationStrength`](striationstrength.md) — The intensity of the halo colors.
- [`time`](time.md) — The current time of the effect.
