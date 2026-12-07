---
title: "spin"
path: /documentation/quartzcore/caemitterlayer/spin
url: https://developer.apple.com/documentation/quartzcore/caemitterlayer/spin
kind: property
module: Core Animation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+"
---

# spin

*Instance Property*

Defines a multiplier applied to the cell-defined particle spin. Animatable.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+

```swift
var spin: Float { get set }
```

## Discussion

Default value is `1.0`.

## See Also

### Emitter Cell Attribute Multipliers

- [`scale`](scale.md) — Defines a multiplier applied to the cell-defined particle scale.
- [`seed`](seed.md) — Specifies the seed used to initialize the random number generator.
- [`velocity`](velocity.md) — Defines a multiplier applied to the cell-defined particle velocity. Animatable.
- [`birthRate`](birthrate.md) — Defines a multiplier that is applied to the cell-defined birth rate. Animatable
- [`emitterMode`](emittermode.md) — Specifies the emitter mode.
- [`lifetime`](lifetime.md) — Defines a multiplier applied to the cell-defined lifetime range when particles are created. Animatable.
- [`preservesDepth`](preservesdepth.md) — Defines whether the layer flattens the particles into its plane.
