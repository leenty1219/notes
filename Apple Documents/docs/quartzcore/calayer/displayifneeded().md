---
title: "displayIfNeeded()"
path: /documentation/quartzcore/calayer/displayifneeded()
url: https://developer.apple.com/documentation/quartzcore/calayer/displayifneeded()
kind: method
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# displayIfNeeded()

*Instance Method*

Initiates the update process for a layer if it is currently marked as needing an update.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
func displayIfNeeded()
```

## Discussion

You can call this method as needed to force an update to your layer’s contents outside of the normal update cycle. Doing so is generally not needed, though. The preferred way to update a layer is to call [`setNeedsDisplay()`](setneedsdisplay().md) and let the system update the layer during the next cycle.

## See Also

### Updating layer display

- [`setNeedsDisplay()`](setneedsdisplay().md) — Marks the layer’s contents as needing to be updated.
- [`setNeedsDisplay(_:)`](setneedsdisplay(__)~e38427.md) — Marks the region within the specified rectangle as needing to be updated.
- [`needsDisplayOnBoundsChange`](needsdisplayonboundschange.md) — A Boolean indicating whether the layer contents must be updated when its bounds rectangle changes.
- [`needsDisplay()`](needsdisplay().md) — Returns a Boolean indicating whether the layer has been marked as needing an update.
- [`needsDisplay(forKey:)`](needsdisplay(forkey_)~f70af0.md) — Returns a Boolean indicating whether changes to the specified key require the layer to be redisplayed.
