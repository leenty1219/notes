---
title: "needsDisplay()"
path: /documentation/quartzcore/calayer/needsdisplay()
url: https://developer.apple.com/documentation/quartzcore/calayer/needsdisplay()
kind: method
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# needsDisplay()

*Instance Method*

Returns a Boolean indicating whether the layer has been marked as needing an update.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
func needsDisplay() -> Bool
```

## Return Value

[`true`](../../swift/true.md) if the layer needs to be updated.

## See Also

### Updating layer display

- [`setNeedsDisplay()`](setneedsdisplay().md) — Marks the layer’s contents as needing to be updated.
- [`setNeedsDisplay(_:)`](setneedsdisplay(__)~e38427.md) — Marks the region within the specified rectangle as needing to be updated.
- [`needsDisplayOnBoundsChange`](needsdisplayonboundschange.md) — A Boolean indicating whether the layer contents must be updated when its bounds rectangle changes.
- [`displayIfNeeded()`](displayifneeded().md) — Initiates the update process for a layer if it is currently marked as needing an update.
- [`needsDisplay(forKey:)`](needsdisplay(forkey_)~f70af0.md) — Returns a Boolean indicating whether changes to the specified key require the layer to be redisplayed.
