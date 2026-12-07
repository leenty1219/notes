---
title: "addOverlays(_:)"
path: /documentation/mapkit/mkmapview/addoverlays(_:)
url: https://developer.apple.com/documentation/mapkit/mkmapview/addoverlays(_:)
kind: method
module: MapKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# addOverlays(_:)

*Instance Method*

Adds an array of overlay objects to the map.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
func addOverlays(_ overlays: [any MKOverlay])
```

## Parameters

- `overlays`: An array of objects, each of which needs to conform to the [`MKOverlay`](../mkoverlay.md) protocol.

## Discussion

The map view adds the specified objects to the group of overlay objects in the [`MKOverlayLevel.aboveLabels`](../mkoverlaylevel/abovelabels.md) level. Adding an overlay causes the map view to begin monitoring the area that the overlay represents. As soon as the bounding rectangle of the overlay intersects the visible portion of the map, the map view tries to draw the overlay, or adds the corresponding overlay view to the map. Implement the [`mapView(_:rendererFor:)`](../mkmapviewdelegate/mapview(__rendererfor_)~e80e50.md) method of the map view’s delegate object to provide the overlay view.

To remove multiple overlays from a map, use the [`removeOverlays(_:)`](removeoverlays(__)~cf0135.md) method.

## See Also

### Related Documentation

- [`removeOverlay(_:)`](removeoverlay(__)~5df06e.md) — Removes a single overlay object from the map.
- [`removeOverlays(_:)`](removeoverlays(__)~cf0135.md) — Removes one or more overlay objects from the map.

### Adding and inserting overlays

- [`addOverlay(_:level:)`](addoverlay(__level_)~6b4996.md) — Adds the overlay object to the map at the specified level.
- [`addOverlays(_:level:)`](addoverlays(__level_)~2e7831.md) — Adds an array of overlay objects to the map at the specified level.
- [`addOverlay(_:)`](addoverlay(__)~e8830c.md) — Adds a single overlay object to the map.
- [`insertOverlay(_:at:level:)`](insertoverlay(__at_level_)~3f7964.md) — Inserts an overlay object into the level at the specified index.
- [`insertOverlay(_:at:)`](insertoverlay(__at_)~857264.md) — Inserts an overlay object into the list associated with the map.
- [`insertOverlay(_:above:)`](insertoverlay(__above_)~807ce9.md) — Inserts one overlay object above another.
- [`insertOverlay(_:below:)`](insertoverlay(__below_)~6f90fc.md) — Inserts one overlay object below another.
- [`exchangeOverlay(_:with:)`](exchangeoverlay(__with_)~acda5a.md) — Exchanges the positions of two overlay objects.
- [`exchangeOverlay(at:withOverlayAt:)`](exchangeoverlay(at_withoverlayat_)~f94a9d.md) — Exchanges the position of two overlay objects at the specified index.
