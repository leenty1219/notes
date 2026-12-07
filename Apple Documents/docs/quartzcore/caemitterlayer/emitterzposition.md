---
title: "emitterZPosition"
path: /documentation/quartzcore/caemitterlayer/emitterzposition
url: https://developer.apple.com/documentation/quartzcore/caemitterlayer/emitterzposition
kind: property
module: Core Animation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+"
---

# emitterZPosition

*Instance Property*

Specifies the center of the particle emitter shape along the z-axis. Animatable.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+

```swift
var emitterZPosition: CGFloat { get set }
```

## Discussion

See [Emitter Shape](../emitter-shape.md) for details of how the emitterZPosition relates to the possible emitter shapes.

Default is `0.0`.

## See Also

### Emitter Geometry

- [`renderMode`](rendermode.md) — Defines how particle cells are rendered into the layer.
- [`emitterPosition`](emitterposition.md) — The position of the center of the particle emitter. Animatable.
- [`emitterShape`](emittershape.md) — Specifies the emitter shape.
- [`emitterDepth`](emitterdepth.md) — Determines the depth of the emitter shape.
- [`emitterSize`](emittersize.md) — Determines the size of the particle emitter shape. Animatable.
