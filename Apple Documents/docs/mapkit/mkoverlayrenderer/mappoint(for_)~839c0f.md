---
title: "mapPoint(for:)"
path: /documentation/mapkit/mkoverlayrenderer/mappoint(for:)
url: https://developer.apple.com/documentation/mapkit/mkoverlayrenderer/mappoint(for:)
kind: method
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# mapPoint(for:)

*Instance Method*

Returns the point on the map that corresponds to the specified point in the overlay renderer’s drawing area.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
func mapPoint(for point: CGPoint) -> MKMapPoint
```

## Parameters

- `point`: The point in the overlay’s drawing area that you want to convert.

## Return Value

The point on the two-dimensional map projection corresponding to the specified point.

## Discussion

You may call this method safely from your view’s [`draw(_:zoomScale:in:)`](draw(__zoomscale_in_)~d71d8b.md) method.

## See Also

### Converting points on the map

- [`point(for:)`](point(for_)~001099.md) — Returns the point in the overlay renderer’s drawing area corresponding to the specified point on the map.
- [`rect(for:)`](rect(for_)~62b50c.md) — Returns the rectangle in the overlay renderer’s drawing area corresponding to the specified rectangle on the map.
- [`mapRect(for:)`](maprect(for_)~c30368.md) — Returns the rectangle on the map that corresponds to the specified rectangle in the overlay renderer’s drawing area.
