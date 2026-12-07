---
title: "scale"
path: /documentation/quartzcore/caemitterlayer/scale
url: https://developer.apple.com/documentation/quartzcore/caemitterlayer/scale
kind: property
module: Core Animation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+"
---

# scale

*Instance Property*

Defines a multiplier applied to the cell-defined particle scale.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+

```swift
var scale: Float { get set }
```

## Discussion

Default value is `1.0`.

## See Also

### Emitter Cell Attribute Multipliers

- [`seed`](seed.md) — Specifies the seed used to initialize the random number generator.
- [`spin`](spin.md) — Defines a multiplier applied to the cell-defined particle spin. Animatable.
- [`velocity`](velocity.md) — Defines a multiplier applied to the cell-defined particle velocity. Animatable.
- [`birthRate`](birthrate.md) — Defines a multiplier that is applied to the cell-defined birth rate. Animatable
- [`emitterMode`](emittermode.md) — Specifies the emitter mode.
- [`lifetime`](lifetime.md) — Defines a multiplier applied to the cell-defined lifetime range when particles are created. Animatable.
- [`preservesDepth`](preservesdepth.md) — Defines whether the layer flattens the particles into its plane.
