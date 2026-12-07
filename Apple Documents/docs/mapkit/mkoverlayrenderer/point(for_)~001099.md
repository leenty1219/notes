---
title: "point(for:)"
path: /documentation/mapkit/mkoverlayrenderer/point(for:)
url: https://developer.apple.com/documentation/mapkit/mkoverlayrenderer/point(for:)
kind: method
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# point(for:)

*Instance Method*

Returns the point in the overlay renderer’s drawing area corresponding to the specified point on the map.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
func point(for mapPoint: MKMapPoint) -> CGPoint
```

## Parameters

- `mapPoint`: A point on the two-dimensional map projection. If you have a coordinate value (latitude and longitude), you can use the [`init(_:)`](../mkmappoint/init(__)~00a2b9.md) function to convert that coordinate to a map point.

## Return Value

The point in the overlay’s drawing area that corresponds to the map point.

## Discussion

You may call this method safely from your view’s [`draw(_:zoomScale:in:)`](draw(__zoomscale_in_)~d71d8b.md) method.

## See Also

### Converting points on the map

- [`mapPoint(for:)`](mappoint(for_)~839c0f.md) — Returns the point on the map that corresponds to the specified point in the overlay renderer’s drawing area.
- [`rect(for:)`](rect(for_)~62b50c.md) — Returns the rectangle in the overlay renderer’s drawing area corresponding to the specified rectangle on the map.
- [`mapRect(for:)`](maprect(for_)~c30368.md) — Returns the rectangle on the map that corresponds to the specified rectangle in the overlay renderer’s drawing area.
