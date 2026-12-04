---
title: "renderMode"
path: /documentation/quartzcore/caemitterlayer/rendermode
url: https://developer.apple.com/documentation/quartzcore/caemitterlayer/rendermode
kind: property
module: Core Animation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+"
---

# renderMode

*Instance Property*

Defines how particle cells are rendered into the layer.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+

```swift
var renderMode: CAEmitterLayerRenderMode { get set }
```

## Discussion

The possible values for render modes are shown in [Emitter Modes](../emitter-modes.md). The default value is [`unordered`](../caemitterlayerrendermode/unordered.md).

## See Also

### Emitter Geometry

- [`emitterPosition`](emitterposition.md) — The position of the center of the particle emitter. Animatable.
- [`emitterShape`](emittershape.md) — Specifies the emitter shape.
- [`emitterZPosition`](emitterzposition.md) — Specifies the center of the particle emitter shape along the z-axis. Animatable.
- [`emitterDepth`](emitterdepth.md) — Determines the depth of the emitter shape.
- [`emitterSize`](emittersize.md) — Determines the size of the particle emitter shape. Animatable.
