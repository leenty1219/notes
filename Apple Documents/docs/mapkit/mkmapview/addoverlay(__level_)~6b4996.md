---
title: "addOverlay(_:level:)"
path: /documentation/mapkit/mkmapview/addoverlay(_:level:)
url: https://developer.apple.com/documentation/mapkit/mkmapview/addoverlay(_:level:)
kind: method
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# addOverlay(_:level:)

*Instance Method*

Adds the overlay object to the map at the specified level.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
func addOverlay(_ overlay: any MKOverlay, level: MKOverlayLevel)
```

## Parameters

- `overlay`: The overlay object to add. This object needs to conform to the [`MKOverlay`](../mkoverlay.md) protocol.
- `level`: The map level at which to place the overlay. For a list of possible values for this parameter, see [`MKOverlayLevel`](../mkoverlaylevel.md).

## Discussion

Positioning an overlay at a specific level places that overlay’s visual representation in front of or behind other map content such as map labels and point-of-interest icons.

This method adds the specified overlay to the end of the list of overlay objects at the given level. Adding an overlay also causes the map view to begin monitoring the area they represent. As soon as the bounding rectangle of the overlay intersects the visible portion of the map, the map view calls your delegate’s [`mapView(_:rendererFor:)`](../mkmapviewdelegate/mapview(__rendererfor_)~e80e50.md) method to get the renderer object to use when drawing the overlay.

To remove an overlay from a map, use the [`removeOverlay(_:)`](removeoverlay(__)~5df06e.md) method.

## See Also

### Adding and inserting overlays

- [`addOverlays(_:level:)`](addoverlays(__level_)~2e7831.md) — Adds an array of overlay objects to the map at the specified level.
- [`addOverlay(_:)`](addoverlay(__)~e8830c.md) — Adds a single overlay object to the map.
- [`addOverlays(_:)`](addoverlays(__)~0f1b09.md) — Adds an array of overlay objects to the map.
- [`insertOverlay(_:at:level:)`](insertoverlay(__at_level_)~3f7964.md) — Inserts an overlay object into the level at the specified index.
- [`insertOverlay(_:at:)`](insertoverlay(__at_)~857264.md) — Inserts an overlay object into the list associated with the map.
- [`insertOverlay(_:above:)`](insertoverlay(__above_)~807ce9.md) — Inserts one overlay object above another.
- [`insertOverlay(_:below:)`](insertoverlay(__below_)~6f90fc.md) — Inserts one overlay object below another.
- [`exchangeOverlay(_:with:)`](exchangeoverlay(__with_)~acda5a.md) — Exchanges the positions of two overlay objects.
- [`exchangeOverlay(at:withOverlayAt:)`](exchangeoverlay(at_withoverlayat_)~f94a9d.md) — Exchanges the position of two overlay objects at the specified index.
