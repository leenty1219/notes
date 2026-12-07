---
title: "layoutIfNeeded()"
path: /documentation/quartzcore/calayer/layoutifneeded()
url: https://developer.apple.com/documentation/quartzcore/calayer/layoutifneeded()
kind: method
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# layoutIfNeeded()

*Instance Method*

Recalculate the receiver’s layout, if required.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
func layoutIfNeeded()
```

## Discussion

When this message is received, the layer’s super layers are traversed until a ancestor layer is found that does not require layout. Then layout is performed on the entire layer-tree beneath that ancestor.

## See Also

### Managing layer resizing and layout

- [`layoutManager`](layoutmanager.md) — The object responsible for laying out the layer’s sublayers.
- [`setNeedsLayout()`](setneedslayout().md) — Invalidates the layer’s layout and marks it as needing an update.
- [`layoutSublayers()`](layoutsublayers().md) — Tells the layer to update its layout.
- [`needsLayout()`](needslayout().md) — Returns a Boolean indicating whether the layer has been marked as needing a layout update.
- [`autoresizingMask`](autoresizingmask.md) — A bitmask defining how the layer is resized when the bounds of its superlayer changes.
- [`resize(withOldSuperlayerSize:)`](resize(witholdsuperlayersize_)~57e3b8.md) — Informs the receiver that the size of its superlayer changed.
- [`resizeSublayers(withOldSize:)`](resizesublayers(witholdsize_)~56f3ee.md) — Informs the receiver’s sublayers that the receiver’s size has changed.
- [`preferredFrameSize()`](preferredframesize().md) — Returns the preferred size of the layer in the coordinate space of its superlayer.
