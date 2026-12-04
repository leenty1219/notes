---
title: "showAnnotations(_:animated:)"
path: /documentation/mapkit/mkmapview/showannotations(_:animated:)
url: https://developer.apple.com/documentation/mapkit/mkmapview/showannotations(_:animated:)
kind: method
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# showAnnotations(_:animated:)

*Instance Method*

Sets the visible region so that the map displays the specified annotations.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
func showAnnotations(_ annotations: [any MKAnnotation], animated: Bool)
```

## Parameters

- `annotations`: The annotations that you want to be visible on the map.
- `animated`: Specify [`true`](../../swift/true.md) if you want the map view to animate the region change, or [`false`](../../swift/false.md) if you want the map to display the new region immediately without animations.

## Discussion

Calling this method updates the value in the [`region`](region.md) property, and potentially other properties, to reflect the new map region.

## See Also

### Manipulating the visible portion of the map

- [`region`](region.md) — The area the map view displays.
- [`setRegion(_:animated:)`](setregion(__animated_)~dc6b5f.md) — Changes the currently visible region, and optionally animates the change.
- [`centerCoordinate`](centercoordinate.md) — The map coordinate at the center of the map view.
- [`setCenter(_:animated:)`](setcenter(__animated_)~376cf4.md) — Changes the center coordinate of the map, and optionally animates the change.
- [`visibleMapRect`](visiblemaprect.md) — The area visible in the map view.
- [`setVisibleMapRect(_:animated:)`](setvisiblemaprect(__animated_)~740052.md) — Changes the currently visible portion of the map, and optionally animates the change.
- [`setVisibleMapRect(_:edgePadding:animated:)`](setvisiblemaprect(__edgepadding_animated_)~28fbf8.md) — Changes the currently visible portion of the map, allowing you to specify additional space around the edges.
