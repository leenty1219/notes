---
title: "isOpaque"
path: /documentation/quartzcore/calayer/isopaque
url: https://developer.apple.com/documentation/quartzcore/calayer/isopaque
kind: property
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# isOpaque

*Instance Property*

A Boolean value indicating whether the layer contains completely opaque content.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
var isOpaque: Bool { get set }
```

## Discussion

The default value of this property is [`false`](../../swift/false.md). If your app draws completely opaque content that fills the layer’s bounds, setting this property to [`true`](../../swift/true.md) lets the system optimize the rendering behavior for the layer. Specifically, when the layer creates the backing store for your drawing commands, Core Animation omits the alpha channel of that backing store. Doing so can improve the performance of compositing operations. If you set the value of this property to [`true`](../../swift/true.md), you must fill the layer’s bounds with opaque content.

Setting this property affects only the backing store managed by Core Animation. If you assign an image with an alpha channel to the layer’s [`contents`](contents.md) property, that image retains its alpha channel regardless of the value of this property.

## See Also

### Configuring the layer’s rendering behavior

- [`edgeAntialiasingMask`](edgeantialiasingmask.md) — A bitmask defining how the edges of the receiver are rasterized.
- [`contentsAreFlipped()`](contentsareflipped().md) — Returns a Boolean indicating whether the layer content is implicitly flipped when rendered.
- [`isGeometryFlipped`](isgeometryflipped.md) — A Boolean that indicates whether the geometry of the layer and its sublayers is flipped vertically.
- [`drawsAsynchronously`](drawsasynchronously.md) — A Boolean indicating whether drawing commands are deferred and processed asynchronously in a background thread.
- [`shouldRasterize`](shouldrasterize.md) — A Boolean that indicates whether the layer is rendered as a bitmap before compositing. Animatable
- [`rasterizationScale`](rasterizationscale.md) — The scale at which to rasterize content, relative to the coordinate space of the layer. Animatable
- [`contentsFormat`](contentsformat.md) — A hint for the desired storage format of the layer contents.
- [`render(in:)`](render(in_)~cbe696.md) — Renders the layer and its sublayers into the specified context.
