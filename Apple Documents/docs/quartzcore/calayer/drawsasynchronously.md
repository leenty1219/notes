---
title: "drawsAsynchronously"
path: /documentation/quartzcore/calayer/drawsasynchronously
url: https://developer.apple.com/documentation/quartzcore/calayer/drawsasynchronously
kind: property
module: Core Animation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+"
---

# drawsAsynchronously

*Instance Property*

A Boolean indicating whether drawing commands are deferred and processed asynchronously in a background thread.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+

```swift
var drawsAsynchronously: Bool { get set }
```

## Discussion

When this property is set to [`true`](../../swift/true.md), the graphics context used to draw the layer’s contents queues drawing commands and executes them on a background thread rather than executing them synchronously. Performing these commands asynchronously can improve performance in some apps. However, you should always measure the actual performance benefits before enabling this capability.

The default value for this property is [`false`](../../swift/false.md).

## See Also

### Configuring the layer’s rendering behavior

- [`isOpaque`](isopaque.md) — A Boolean value indicating whether the layer contains completely opaque content.
- [`edgeAntialiasingMask`](edgeantialiasingmask.md) — A bitmask defining how the edges of the receiver are rasterized.
- [`contentsAreFlipped()`](contentsareflipped().md) — Returns a Boolean indicating whether the layer content is implicitly flipped when rendered.
- [`isGeometryFlipped`](isgeometryflipped.md) — A Boolean that indicates whether the geometry of the layer and its sublayers is flipped vertically.
- [`shouldRasterize`](shouldrasterize.md) — A Boolean that indicates whether the layer is rendered as a bitmap before compositing. Animatable
- [`rasterizationScale`](rasterizationscale.md) — The scale at which to rasterize content, relative to the coordinate space of the layer. Animatable
- [`contentsFormat`](contentsformat.md) — A hint for the desired storage format of the layer contents.
- [`render(in:)`](render(in_)~cbe696.md) — Renders the layer and its sublayers into the specified context.
