---
title: "setCenter(_:animated:)"
path: /documentation/mapkit/mkmapview/setcenter(_:animated:)
url: https://developer.apple.com/documentation/mapkit/mkmapview/setcenter(_:animated:)
kind: method
module: MapKit
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# setCenter(_:animated:)

*Instance Method*

Changes the center coordinate of the map, and optionally animates the change.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
func setCenter(_ coordinate: CLLocationCoordinate2D, animated: Bool)
```

## Parameters

- `coordinate`: The new center coordinate for the map.
- `animated`: Specify [`true`](../../swift/true.md) if you want the map view to scroll to the new location or [`false`](../../swift/false.md) if you want the map to display the new location immediately.

## Discussion

Changing the center coordinate centers the map on the new coordinate without changing the current zoom level. It also updates the value in the [`region`](region.md) property to reflect the new center coordinate and the new span values needed to maintain the current zoom level.

## See Also

### Manipulating the visible portion of the map

- [`region`](region.md) — The area the map view displays.
- [`setRegion(_:animated:)`](setregion(__animated_)~dc6b5f.md) — Changes the currently visible region, and optionally animates the change.
- [`centerCoordinate`](centercoordinate.md) — The map coordinate at the center of the map view.
- [`showAnnotations(_:animated:)`](showannotations(__animated_)~490aa6.md) — Sets the visible region so that the map displays the specified annotations.
- [`visibleMapRect`](visiblemaprect.md) — The area visible in the map view.
- [`setVisibleMapRect(_:animated:)`](setvisiblemaprect(__animated_)~740052.md) — Changes the currently visible portion of the map, and optionally animates the change.
- [`setVisibleMapRect(_:edgePadding:animated:)`](setvisiblemaprect(__edgepadding_animated_)~28fbf8.md) — Changes the currently visible portion of the map, allowing you to specify additional space around the edges.
