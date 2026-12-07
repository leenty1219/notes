---
title: "setNeedsLayout()"
path: /documentation/quartzcore/calayer/setneedslayout()
url: https://developer.apple.com/documentation/quartzcore/calayer/setneedslayout()
kind: method
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# setNeedsLayout()

*Instance Method*

Invalidates the layer’s layout and marks it as needing an update.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
func setNeedsLayout()
```

## Discussion

You can call this method to indicate that the layout of a layer’s sublayers has changed and must be updated. The system typically calls this method automatically when the layer’s bounds change or when sublayers are added or removed. In macOS, if your layer’s [`layoutManager`](layoutmanager.md) property contains an object that implements the `invalidateLayout(of:)` method in Swift or the `invalidateLayoutOfLayer:` method in Objective-C, the system calls that method too.

During the next update cycle, the system calls the [`layoutSublayers()`](layoutsublayers().md) method of any layers requiring layout updates.

## See Also

### Managing layer resizing and layout

- [`layoutManager`](layoutmanager.md) — The object responsible for laying out the layer’s sublayers.
- [`layoutSublayers()`](layoutsublayers().md) — Tells the layer to update its layout.
- [`layoutIfNeeded()`](layoutifneeded().md) — Recalculate the receiver’s layout, if required.
- [`needsLayout()`](needslayout().md) — Returns a Boolean indicating whether the layer has been marked as needing a layout update.
- [`autoresizingMask`](autoresizingmask.md) — A bitmask defining how the layer is resized when the bounds of its superlayer changes.
- [`resize(withOldSuperlayerSize:)`](resize(witholdsuperlayersize_)~57e3b8.md) — Informs the receiver that the size of its superlayer changed.
- [`resizeSublayers(withOldSize:)`](resizesublayers(witholdsize_)~56f3ee.md) — Informs the receiver’s sublayers that the receiver’s size has changed.
- [`preferredFrameSize()`](preferredframesize().md) — Returns the preferred size of the layer in the coordinate space of its superlayer.
