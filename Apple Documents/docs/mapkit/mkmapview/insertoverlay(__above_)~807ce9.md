---
title: "insertOverlay(_:above:)"
path: /documentation/mapkit/mkmapview/insertoverlay(_:above:)
url: https://developer.apple.com/documentation/mapkit/mkmapview/insertoverlay(_:above:)
kind: method
module: MapKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# insertOverlay(_:above:)

*Instance Method*

Inserts one overlay object above another.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
func insertOverlay(_ overlay: any MKOverlay, above sibling: any MKOverlay)
```

## Parameters

- `overlay`: The overlay object to insert.
- `sibling`: An existing object in the [`overlays`](overlays.md) array. This object needs to exist in the array and can’t be `nil`.

## Discussion

This method inserts the overlay into the [`MKOverlayLevel.aboveLabels`](../mkoverlaylevel/abovelabels.md) level and positions it relative to the specified sibling. When displaying it, the map view displays the overlay’s contents above that of its sibling. If the sibling isn’t in the same map level, this method appends the overlay to the end of the list of overlays at the indicated level.

## See Also

### Adding and inserting overlays

- [`addOverlay(_:level:)`](addoverlay(__level_)~6b4996.md) — Adds the overlay object to the map at the specified level.
- [`addOverlays(_:level:)`](addoverlays(__level_)~2e7831.md) — Adds an array of overlay objects to the map at the specified level.
- [`addOverlay(_:)`](addoverlay(__)~e8830c.md) — Adds a single overlay object to the map.
- [`addOverlays(_:)`](addoverlays(__)~0f1b09.md) — Adds an array of overlay objects to the map.
- [`insertOverlay(_:at:level:)`](insertoverlay(__at_level_)~3f7964.md) — Inserts an overlay object into the level at the specified index.
- [`insertOverlay(_:at:)`](insertoverlay(__at_)~857264.md) — Inserts an overlay object into the list associated with the map.
- [`insertOverlay(_:below:)`](insertoverlay(__below_)~6f90fc.md) — Inserts one overlay object below another.
- [`exchangeOverlay(_:with:)`](exchangeoverlay(__with_)~acda5a.md) — Exchanges the positions of two overlay objects.
- [`exchangeOverlay(at:withOverlayAt:)`](exchangeoverlay(at_withoverlayat_)~f94a9d.md) — Exchanges the position of two overlay objects at the specified index.
