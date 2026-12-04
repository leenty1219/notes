---
title: "setNeedsDisplay()"
path: /documentation/quartzcore/calayer/setneedsdisplay()
url: https://developer.apple.com/documentation/quartzcore/calayer/setneedsdisplay()
kind: method
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# setNeedsDisplay()

*Instance Method*

Marks the layer’s contents as needing to be updated.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
func setNeedsDisplay()
```

## Discussion

Calling this method causes the layer to recache its content. This results in the layer potentially calling either the [`display(_:)`](../calayerdelegate/display(__)~e12f83.md) or [`draw(_:in:)`](../calayerdelegate/draw(__in_)~38d64b.md) method of its delegate. The existing content in the layer’s [`contents`](contents.md) property is removed to make way for the new content.

## See Also

### Updating layer display

- [`setNeedsDisplay(_:)`](setneedsdisplay(__)~e38427.md) — Marks the region within the specified rectangle as needing to be updated.
- [`needsDisplayOnBoundsChange`](needsdisplayonboundschange.md) — A Boolean indicating whether the layer contents must be updated when its bounds rectangle changes.
- [`displayIfNeeded()`](displayifneeded().md) — Initiates the update process for a layer if it is currently marked as needing an update.
- [`needsDisplay()`](needsdisplay().md) — Returns a Boolean indicating whether the layer has been marked as needing an update.
- [`needsDisplay(forKey:)`](needsdisplay(forkey_)~f70af0.md) — Returns a Boolean indicating whether changes to the specified key require the layer to be redisplayed.
