---
title: "emitterPosition"
path: /documentation/quartzcore/caemitterlayer/emitterposition
url: https://developer.apple.com/documentation/quartzcore/caemitterlayer/emitterposition
kind: property
module: Core Animation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+"
---

# emitterPosition

*Instance Property*

The position of the center of the particle emitter. Animatable.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+

```swift
var emitterPosition: CGPoint { get set }
```

## Discussion

See [Emitter Shape](../emitter-shape.md) for details of how the `emitterPosition` relates to the possible emitter shapes.

Default is `(0.0,0.0)`.

## See Also

### Emitter Geometry

- [`renderMode`](rendermode.md) — Defines how particle cells are rendered into the layer.
- [`emitterShape`](emittershape.md) — Specifies the emitter shape.
- [`emitterZPosition`](emitterzposition.md) — Specifies the center of the particle emitter shape along the z-axis. Animatable.
- [`emitterDepth`](emitterdepth.md) — Determines the depth of the emitter shape.
- [`emitterSize`](emittersize.md) — Determines the size of the particle emitter shape. Animatable.
