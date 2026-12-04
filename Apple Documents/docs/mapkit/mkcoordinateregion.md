---
title: "MKCoordinateRegion"
path: /documentation/mapkit/mkcoordinateregion
url: https://developer.apple.com/documentation/mapkit/mkcoordinateregion
kind: struct
module: MapKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# MKCoordinateRegion

*Structure*

A rectangular geographic region that centers around a specific latitude and longitude.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct MKCoordinateRegion
```

## Topics

### Creating a region

- [`init()`](mkcoordinateregion/init().md) — Creates a coordinate region.
- [`init(center:latitudinalMeters:longitudinalMeters:)`](mkcoordinateregion/init(center_latitudinalmeters_longitudinalmeters_)~331080.md) — Creates a new coordinate region from the specified coordinate and distance values.
- [`init(_:)`](mkcoordinateregion/init(__)~00a2b9.md) — Returns the region that corresponds to the specified map rectangle.
- [`init(center:span:)`](mkcoordinateregion/init(center_span_)~064f64.md) — Creates a coordinate region with a span around the specified center coordinate.

### Getting the region coordinates

- [`center`](mkcoordinateregion/center.md) — The center point of the region.
- [`span`](mkcoordinateregion/span.md) — The horizontal and vertical span representing the amount of map to display.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Map coordinates

- [`MKCoordinateSpan`](mkcoordinatespan.md) — The width and height of a map region.
- [`MKMapRect`](mkmaprect.md) — A rectangular area on a two-dimensional map projection.
- [`MKMapPoint`](mkmappoint.md) — A point on a two-dimensional map projection.
- [`MKMapSize`](mkmapsize.md) — Width and height information on a two-dimensional map projection.
- [`MKDistanceFormatter`](mkdistanceformatter.md) — A utility object that converts between a geographic distance and a string-based expression of that distance.
