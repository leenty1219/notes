---
title: "setVisibleMapRect(_:edgePadding:animated:)"
path: /documentation/mapkit/mkmapview/setvisiblemaprect(_:edgepadding:animated:)
url: https://developer.apple.com/documentation/mapkit/mkmapview/setvisiblemaprect(_:edgepadding:animated:)
kind: method
module: MapKit
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# setVisibleMapRect(_:edgePadding:animated:)

*Instance Method*

Changes the currently visible portion of the map, allowing you to specify additional space around the edges.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
func setVisibleMapRect(_ mapRect: MKMapRect, edgePadding insets: UIEdgeInsets, animated animate: Bool)
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS*

```swift
func setVisibleMapRect(_ mapRect: MKMapRect, edgePadding insets: NSEdgeInsets, animated animate: Bool)
```
*Platforms: macOS*

## Parameters

- `mapRect`: The map rectangle to make visible in the map view.
- `insets`: The amount of additional space (measured in screen points) to make visible around the specified rectangle.
- `animate`: Specify [`true`](../../swift/true.md) if you want the map view to animate the transition to the new map rectangle or [`false`](../../swift/false.md) if you want the map to center on the specified rectangle immediately.

## See Also

### Manipulating the visible portion of the map

- [`region`](region.md) — The area the map view displays.
- [`setRegion(_:animated:)`](setregion(__animated_)~dc6b5f.md) — Changes the currently visible region, and optionally animates the change.
- [`centerCoordinate`](centercoordinate.md) — The map coordinate at the center of the map view.
- [`setCenter(_:animated:)`](setcenter(__animated_)~376cf4.md) — Changes the center coordinate of the map, and optionally animates the change.
- [`showAnnotations(_:animated:)`](showannotations(__animated_)~490aa6.md) — Sets the visible region so that the map displays the specified annotations.
- [`visibleMapRect`](visiblemaprect.md) — The area visible in the map view.
- [`setVisibleMapRect(_:animated:)`](setvisiblemaprect(__animated_)~740052.md) — Changes the currently visible portion of the map, and optionally animates the change.
