---
title: "MKMapPointMake"
path: /documentation/mapkit/mkmappointmake
url: https://developer.apple.com/documentation/mapkit/mkmappointmake
kind: func
module: MapKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# MKMapPointMake

*Function*

Creates a new map point structure from the specified values.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
static MKMapPoint MKMapPointMake(double x, double y);
```

## Parameters

- `x`: The point along the east-west axis of the map projection.
- `y`: The point along the north-south axis of the map projection.

## Return Value

A map point with the specified values.

## See Also

### Functions

- [`MKCoordinateRegionMake`](mkcoordinateregionmake.md) — Creates a new coordinate region from the specified coordinate and span values.
- [`init(center:latitudinalMeters:longitudinalMeters:)`](mkcoordinateregion/init(center_latitudinalmeters_longitudinalmeters_)~331080.md) — Creates a new coordinate region from the specified coordinate and distance values.
- [`MKCoordinateSpanMake`](mkcoordinatespanmake.md) — Creates a new [`MKCoordinateSpan`](mkcoordinatespan.md) from the specified values.
- [`init(_:)`](mkmappoint/init(__)~00a2b9.md) — Creates the map point data structure that corresponds to the specified coordinate.
- [`MKMapSizeMake`](mkmapsizemake.md) — Creates a new map size structure from the specified values.
