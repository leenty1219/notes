---
title: "preferredFrameSize()"
path: /documentation/quartzcore/calayer/preferredframesize()
url: https://developer.apple.com/documentation/quartzcore/calayer/preferredframesize()
kind: method
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# preferredFrameSize()

*Instance Method*

Returns the preferred size of the layer in the coordinate space of its superlayer.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
func preferredFrameSize() -> CGSize
```

## Return Value

The layer’s preferred frame size.

## Discussion

In macOS, the default implementation of this method calls the `preferredSize(of:)` method in Swift or the `preferredSizeOfLayer:` method in Objective-C of its layout manager—that is, the object in its [`layoutManager`](layoutmanager.md) property. If that object does not exist or does not implement that method, this method returns the size of the layer’s current [`bounds`](bounds.md) rectangle mapped into the coordinate space of its [`superlayer`](superlayer.md).

## See Also

### Managing layer resizing and layout

- [`layoutManager`](layoutmanager.md) — The object responsible for laying out the layer’s sublayers.
- [`setNeedsLayout()`](setneedslayout().md) — Invalidates the layer’s layout and marks it as needing an update.
- [`layoutSublayers()`](layoutsublayers().md) — Tells the layer to update its layout.
- [`layoutIfNeeded()`](layoutifneeded().md) — Recalculate the receiver’s layout, if required.
- [`needsLayout()`](needslayout().md) — Returns a Boolean indicating whether the layer has been marked as needing a layout update.
- [`autoresizingMask`](autoresizingmask.md) — A bitmask defining how the layer is resized when the bounds of its superlayer changes.
- [`resize(withOldSuperlayerSize:)`](resize(witholdsuperlayersize_)~57e3b8.md) — Informs the receiver that the size of its superlayer changed.
- [`resizeSublayers(withOldSize:)`](resizesublayers(witholdsize_)~56f3ee.md) — Informs the receiver’s sublayers that the receiver’s size has changed.
