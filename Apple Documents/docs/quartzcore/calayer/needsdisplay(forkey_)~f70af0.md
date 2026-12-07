---
title: "needsDisplay(forKey:)"
path: /documentation/quartzcore/calayer/needsdisplay(forkey:)
url: https://developer.apple.com/documentation/quartzcore/calayer/needsdisplay(forkey:)
kind: method
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# needsDisplay(forKey:)

*Type Method*

Returns a Boolean indicating whether changes to the specified key require the layer to be redisplayed.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
class func needsDisplay(forKey key: String) -> Bool
```

## Parameters

- `key`: A string that specifies an attribute of the layer.

## Return Value

[`true`](../../swift/true.md) if the layer requires a redisplay.

## Discussion

Subclasses can override this method and return [`true`](../../swift/true.md) if the layer should be redisplayed when the value of the specified attribute changes. Animations changing the value of the attribute also trigger redisplay.

The default implementation of this method returns [`false`](../../swift/false.md).

## See Also

### Related Documentation

- [`defaultAction(forKey:)`](defaultaction(forkey_)~cfecb2.md) — Returns the default action for the current class.
- [`defaultValue(forKey:)`](defaultvalue(forkey_)~55bd2c.md) — Specifies the default value associated with the specified key.

### Updating layer display

- [`setNeedsDisplay()`](setneedsdisplay().md) — Marks the layer’s contents as needing to be updated.
- [`setNeedsDisplay(_:)`](setneedsdisplay(__)~e38427.md) — Marks the region within the specified rectangle as needing to be updated.
- [`needsDisplayOnBoundsChange`](needsdisplayonboundschange.md) — A Boolean indicating whether the layer contents must be updated when its bounds rectangle changes.
- [`displayIfNeeded()`](displayifneeded().md) — Initiates the update process for a layer if it is currently marked as needing an update.
- [`needsDisplay()`](needsdisplay().md) — Returns a Boolean indicating whether the layer has been marked as needing an update.
