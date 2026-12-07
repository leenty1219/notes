---
title: "init(center:latitudinalMeters:longitudinalMeters:)"
path: /documentation/mapkit/mkcoordinateregion/init(center:latitudinalmeters:longitudinalmeters:)
url: https://developer.apple.com/documentation/mapkit/mkcoordinateregion/init(center:latitudinalmeters:longitudinalmeters:)
kind: init
module: MapKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS 9.2+, visionOS, watchOS"
---

# init(center:latitudinalMeters:longitudinalMeters:)

*Initializer*

Creates a new coordinate region from the specified coordinate and distance values.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS 9.2+, visionOS, watchOS

```swift
init(center centerCoordinate: CLLocationCoordinate2D, latitudinalMeters: CLLocationDistance, longitudinalMeters: CLLocationDistance)
```

## Parameters

- `centerCoordinate`: The center point of the new coordinate region.
- `latitudinalMeters`: The north-to-south span of the region (measured in meters) specified as the distance from the center point to the bounds along the north-to-south axis.
- `longitudinalMeters`: The east-to-west span of the region (measured in meters) specified as the distance from the center point to the bounds along the east-to-west axis.

## Return Value

A region with the specified values.

## See Also

### Creating a region

- [`init()`](init().md) — Creates a coordinate region.
- [`init(_:)`](init(__)~00a2b9.md) — Returns the region that corresponds to the specified map rectangle.
- [`init(center:span:)`](init(center_span_)~064f64.md) — Creates a coordinate region with a span around the specified center coordinate.
