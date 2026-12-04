---
title: "contentsFormat"
path: /documentation/quartzcore/calayer/contentsformat
url: https://developer.apple.com/documentation/quartzcore/calayer/contentsformat
kind: property
module: Core Animation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+"
---

# contentsFormat

*Instance Property*

A hint for the desired storage format of the layer contents.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+

```swift
var contentsFormat: CALayerContentsFormat { get set }
```

## Discussion

The default value of this property is [`RGBA8Uint`](../calayercontentsformat/rgba8uint.md).

[`UIView`](../../uikit/uiview.md) and layer-backed [`NSView`](../../appkit/nsview.md) objects may change the value to a format appropriate for the current device.

## See Also

### Configuring the layer’s rendering behavior

- [`isOpaque`](isopaque.md) — A Boolean value indicating whether the layer contains completely opaque content.
- [`edgeAntialiasingMask`](edgeantialiasingmask.md) — A bitmask defining how the edges of the receiver are rasterized.
- [`contentsAreFlipped()`](contentsareflipped().md) — Returns a Boolean indicating whether the layer content is implicitly flipped when rendered.
- [`isGeometryFlipped`](isgeometryflipped.md) — A Boolean that indicates whether the geometry of the layer and its sublayers is flipped vertically.
- [`drawsAsynchronously`](drawsasynchronously.md) — A Boolean indicating whether drawing commands are deferred and processed asynchronously in a background thread.
- [`shouldRasterize`](shouldrasterize.md) — A Boolean that indicates whether the layer is rendered as a bitmap before compositing. Animatable
- [`rasterizationScale`](rasterizationscale.md) — The scale at which to rasterize content, relative to the coordinate space of the layer. Animatable
- [`render(in:)`](render(in_)~cbe696.md) — Renders the layer and its sublayers into the specified context.
