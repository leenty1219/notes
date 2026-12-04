---
title: "setNeedsDisplay(_:)"
path: /documentation/quartzcore/calayer/setneedsdisplay(_:)
url: https://developer.apple.com/documentation/quartzcore/calayer/setneedsdisplay(_:)
kind: method
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# setNeedsDisplay(_:)

*Instance Method*

Marks the region within the specified rectangle as needing to be updated.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
func setNeedsDisplay(_ r: CGRect)
```

## Parameters

- `r`: The rectangular region of the layer to mark as invalid. You must specify this rectangle in the layer’s own coordinate system.

## See Also

### Updating layer display

- [`setNeedsDisplay()`](setneedsdisplay().md) — Marks the layer’s contents as needing to be updated.
- [`needsDisplayOnBoundsChange`](needsdisplayonboundschange.md) — A Boolean indicating whether the layer contents must be updated when its bounds rectangle changes.
- [`displayIfNeeded()`](displayifneeded().md) — Initiates the update process for a layer if it is currently marked as needing an update.
- [`needsDisplay()`](needsdisplay().md) — Returns a Boolean indicating whether the layer has been marked as needing an update.
- [`needsDisplay(forKey:)`](needsdisplay(forkey_)~f70af0.md) — Returns a Boolean indicating whether changes to the specified key require the layer to be redisplayed.
