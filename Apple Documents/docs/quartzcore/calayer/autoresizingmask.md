---
title: "autoresizingMask"
path: /documentation/quartzcore/calayer/autoresizingmask
url: https://developer.apple.com/documentation/quartzcore/calayer/autoresizingmask
kind: property
module: Core Animation
platforms: "Mac Catalyst 13.1+, macOS 10.5+"
---

# autoresizingMask

*Instance Property*

A bitmask defining how the layer is resized when the bounds of its superlayer changes.

**Availability:** Mac Catalyst 13.1+, macOS 10.5+

```swift
var autoresizingMask: CAAutoresizingMask { get set }
```

## Discussion

If your app does not use a layout manager or constraints to handle layout changes, you can assign a value to this property to adjust the layer’s size in response to changes in the superlayer’s bounds. For a list of possible values, see [`CAAutoresizingMask`](../caautoresizingmask.md).

The default value of this property is [`kCALayerNotSizable`](../caautoresizingmask/kcalayernotsizable.md).

## See Also

### Managing layer resizing and layout

- [`layoutManager`](layoutmanager.md) — The object responsible for laying out the layer’s sublayers.
- [`setNeedsLayout()`](setneedslayout().md) — Invalidates the layer’s layout and marks it as needing an update.
- [`layoutSublayers()`](layoutsublayers().md) — Tells the layer to update its layout.
- [`layoutIfNeeded()`](layoutifneeded().md) — Recalculate the receiver’s layout, if required.
- [`needsLayout()`](needslayout().md) — Returns a Boolean indicating whether the layer has been marked as needing a layout update.
- [`resize(withOldSuperlayerSize:)`](resize(witholdsuperlayersize_)~57e3b8.md) — Informs the receiver that the size of its superlayer changed.
- [`resizeSublayers(withOldSize:)`](resizesublayers(witholdsize_)~56f3ee.md) — Informs the receiver’s sublayers that the receiver’s size has changed.
- [`preferredFrameSize()`](preferredframesize().md) — Returns the preferred size of the layer in the coordinate space of its superlayer.
