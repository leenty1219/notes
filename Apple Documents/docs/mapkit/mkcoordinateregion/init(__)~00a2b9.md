---
title: "init(_:)"
path: /documentation/mapkit/mkcoordinateregion/init(_:)
url: https://developer.apple.com/documentation/mapkit/mkcoordinateregion/init(_:)
kind: init
module: MapKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+"
---

# init(_:)

*Initializer*

Returns the region that corresponds to the specified map rectangle.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+

```swift
init(_ rect: MKMapRect)
```

## Parameters

- `rect`: The map rectangle that corresponds to the desired region on a two-dimensional map projection.

## Return Value

The region structure specifying the latitude, longitude, and span values for the specified rectangle.

## See Also

### Creating a region

- [`init()`](init().md) — Creates a coordinate region.
- [`init(center:latitudinalMeters:longitudinalMeters:)`](init(center_latitudinalmeters_longitudinalmeters_)~331080.md) — Creates a new coordinate region from the specified coordinate and distance values.
- [`init(center:span:)`](init(center_span_)~064f64.md) — Creates a coordinate region with a span around the specified center coordinate.
