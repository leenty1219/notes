---
title: "init(center:span:)"
path: /documentation/mapkit/mkcoordinateregion/init(center:span:)
url: https://developer.apple.com/documentation/mapkit/mkcoordinateregion/init(center:span:)
kind: init
module: MapKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# init(center:span:)

*Initializer*

Creates a coordinate region with a span around the specified center coordinate.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
init(center: CLLocationCoordinate2D, span: MKCoordinateSpan)
```

## Parameters

- `center`: The center of the coordinate region.
- `span`: The span around the center of the coordinate region.

## See Also

### Creating a region

- [`init()`](init().md) — Creates a coordinate region.
- [`init(center:latitudinalMeters:longitudinalMeters:)`](init(center_latitudinalmeters_longitudinalmeters_)~331080.md) — Creates a new coordinate region from the specified coordinate and distance values.
- [`init(_:)`](init(__)~00a2b9.md) — Returns the region that corresponds to the specified map rectangle.
