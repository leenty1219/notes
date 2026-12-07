---
title: "needsDisplayOnBoundsChange"
path: /documentation/quartzcore/calayer/needsdisplayonboundschange
url: https://developer.apple.com/documentation/quartzcore/calayer/needsdisplayonboundschange
kind: property
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# needsDisplayOnBoundsChange

*Instance Property*

A Boolean indicating whether the layer contents must be updated when its bounds rectangle changes.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
var needsDisplayOnBoundsChange: Bool { get set }
```

## Discussion

When this property is set to [`true`](../../swift/true.md), the layer automatically calls its [`setNeedsDisplay()`](setneedsdisplay().md) method whenever its [`bounds`](bounds.md) property changes. The default value of this property is [`false`](../../swift/false.md).

## See Also

### Updating layer display

- [`setNeedsDisplay()`](setneedsdisplay().md) — Marks the layer’s contents as needing to be updated.
- [`setNeedsDisplay(_:)`](setneedsdisplay(__)~e38427.md) — Marks the region within the specified rectangle as needing to be updated.
- [`displayIfNeeded()`](displayifneeded().md) — Initiates the update process for a layer if it is currently marked as needing an update.
- [`needsDisplay()`](needsdisplay().md) — Returns a Boolean indicating whether the layer has been marked as needing an update.
- [`needsDisplay(forKey:)`](needsdisplay(forkey_)~f70af0.md) — Returns a Boolean indicating whether changes to the specified key require the layer to be redisplayed.
