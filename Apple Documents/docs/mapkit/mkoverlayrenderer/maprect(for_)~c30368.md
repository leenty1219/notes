---
title: "mapRect(for:)"
path: /documentation/mapkit/mkoverlayrenderer/maprect(for:)
url: https://developer.apple.com/documentation/mapkit/mkoverlayrenderer/maprect(for:)
kind: method
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# mapRect(for:)

*Instance Method*

Returns the rectangle on the map that corresponds to the specified rectangle in the overlay renderer’s drawing area.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
func mapRect(for rect: CGRect) -> MKMapRect
```

## Parameters

- `rect`: The rectangle in the overlay’s drawing area that you want to convert.

## Return Value

The rectangle on the two-dimensional map projection corresponding to the specified rectangle.

## Discussion

You may call this method safely from your view’s [`draw(_:zoomScale:in:)`](draw(__zoomscale_in_)~d71d8b.md) method.

## See Also

### Converting points on the map

- [`point(for:)`](point(for_)~001099.md) — Returns the point in the overlay renderer’s drawing area corresponding to the specified point on the map.
- [`mapPoint(for:)`](mappoint(for_)~839c0f.md) — Returns the point on the map that corresponds to the specified point in the overlay renderer’s drawing area.
- [`rect(for:)`](rect(for_)~62b50c.md) — Returns the rectangle in the overlay renderer’s drawing area corresponding to the specified rectangle on the map.
