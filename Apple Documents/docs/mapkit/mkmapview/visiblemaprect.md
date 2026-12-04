---
title: "visibleMapRect"
path: /documentation/mapkit/mkmapview/visiblemaprect
url: https://developer.apple.com/documentation/mapkit/mkmapview/visiblemaprect
kind: property
module: MapKit
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# visibleMapRect

*Instance Property*

The area visible in the map view.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
var visibleMapRect: MKMapRect { get set }
```

## Discussion

This property represents the same basic information as the [`region`](region.md) property but specified as a map rectangle instead of a region.

Changing the value of this property updates the map view immediately. If you want to animate the change, use the [`setVisibleMapRect(_:animated:)`](setvisiblemaprect(__animated_)~740052.md) method instead.

## See Also

### Manipulating the visible portion of the map

- [`region`](region.md) — The area the map view displays.
- [`setRegion(_:animated:)`](setregion(__animated_)~dc6b5f.md) — Changes the currently visible region, and optionally animates the change.
- [`centerCoordinate`](centercoordinate.md) — The map coordinate at the center of the map view.
- [`setCenter(_:animated:)`](setcenter(__animated_)~376cf4.md) — Changes the center coordinate of the map, and optionally animates the change.
- [`showAnnotations(_:animated:)`](showannotations(__animated_)~490aa6.md) — Sets the visible region so that the map displays the specified annotations.
- [`setVisibleMapRect(_:animated:)`](setvisiblemaprect(__animated_)~740052.md) — Changes the currently visible portion of the map, and optionally animates the change.
- [`setVisibleMapRect(_:edgePadding:animated:)`](setvisiblemaprect(__edgepadding_animated_)~28fbf8.md) — Changes the currently visible portion of the map, allowing you to specify additional space around the edges.
