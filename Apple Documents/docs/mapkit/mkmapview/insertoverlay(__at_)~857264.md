---
title: "insertOverlay(_:at:)"
path: /documentation/mapkit/mkmapview/insertoverlay(_:at:)
url: https://developer.apple.com/documentation/mapkit/mkmapview/insertoverlay(_:at:)
kind: method
module: MapKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# insertOverlay(_:at:)

*Instance Method*

Inserts an overlay object into the list associated with the map.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
func insertOverlay(_ overlay: any MKOverlay, at index: Int)
```

## Parameters

- `overlay`: The overlay object to insert.
- `index`: The index at which to insert the overlay object. If this value is greater than the number of objects in the [`overlays`](overlays.md) property, this method appends the object to the end of the array.

## Discussion

This method inserts the overlay into the [`MKOverlayLevel.aboveLabels`](../mkoverlaylevel/abovelabels.md) level.

## See Also

### Adding and inserting overlays

- [`addOverlay(_:level:)`](addoverlay(__level_)~6b4996.md) — Adds the overlay object to the map at the specified level.
- [`addOverlays(_:level:)`](addoverlays(__level_)~2e7831.md) — Adds an array of overlay objects to the map at the specified level.
- [`addOverlay(_:)`](addoverlay(__)~e8830c.md) — Adds a single overlay object to the map.
- [`addOverlays(_:)`](addoverlays(__)~0f1b09.md) — Adds an array of overlay objects to the map.
- [`insertOverlay(_:at:level:)`](insertoverlay(__at_level_)~3f7964.md) — Inserts an overlay object into the level at the specified index.
- [`insertOverlay(_:above:)`](insertoverlay(__above_)~807ce9.md) — Inserts one overlay object above another.
- [`insertOverlay(_:below:)`](insertoverlay(__below_)~6f90fc.md) — Inserts one overlay object below another.
- [`exchangeOverlay(_:with:)`](exchangeoverlay(__with_)~acda5a.md) — Exchanges the positions of two overlay objects.
- [`exchangeOverlay(at:withOverlayAt:)`](exchangeoverlay(at_withoverlayat_)~f94a9d.md) — Exchanges the position of two overlay objects at the specified index.
