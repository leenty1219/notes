---
title: "resizeSublayers(withOldSize:)"
path: /documentation/quartzcore/calayer/resizesublayers(witholdsize:)
url: https://developer.apple.com/documentation/quartzcore/calayer/resizesublayers(witholdsize:)
kind: method
module: Core Animation
platforms: "Mac Catalyst 13.1+, macOS 10.5+"
---

# resizeSublayers(withOldSize:)

*Instance Method*

Informs the receiver’s sublayers that the receiver’s size has changed.

**Availability:** Mac Catalyst 13.1+, macOS 10.5+

```swift
func resizeSublayers(withOldSize size: CGSize)
```

## Parameters

- `size`: The previous size of the current layer.

## Discussion

When the [`autoresizingMask`](autoresizingmask.md) property is used for resizing and the bounds of this layer change, the layer calls this method. The default implementation calls the [`resize(withOldSuperlayerSize:)`](resize(witholdsuperlayersize_)~57e3b8.md) method of each sublayer to let it know its superlayer’s bounds changed. You should not need to call or override this method directly.

## See Also

### Managing layer resizing and layout

- [`layoutManager`](layoutmanager.md) — The object responsible for laying out the layer’s sublayers.
- [`setNeedsLayout()`](setneedslayout().md) — Invalidates the layer’s layout and marks it as needing an update.
- [`layoutSublayers()`](layoutsublayers().md) — Tells the layer to update its layout.
- [`layoutIfNeeded()`](layoutifneeded().md) — Recalculate the receiver’s layout, if required.
- [`needsLayout()`](needslayout().md) — Returns a Boolean indicating whether the layer has been marked as needing a layout update.
- [`autoresizingMask`](autoresizingmask.md) — A bitmask defining how the layer is resized when the bounds of its superlayer changes.
- [`resize(withOldSuperlayerSize:)`](resize(witholdsuperlayersize_)~57e3b8.md) — Informs the receiver that the size of its superlayer changed.
- [`preferredFrameSize()`](preferredframesize().md) — Returns the preferred size of the layer in the coordinate space of its superlayer.
