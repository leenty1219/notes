---
title: "MKMapSizeMake"
path: /documentation/mapkit/mkmapsizemake
url: https://developer.apple.com/documentation/mapkit/mkmapsizemake
kind: func
module: MapKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# MKMapSizeMake

*Function*

Creates a new map size structure from the specified values.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
static MKMapSize MKMapSizeMake(double width, double height);
```

## Parameters

- `width`: The distance (measured using map points) along the east-west axis of the map projection.
- `height`: The distance (measured using map points) along the north-south axis of the map projection.

## Return Value

A map size with the specified values.

## See Also

### Functions

- [`MKCoordinateRegionMake`](mkcoordinateregionmake.md) — Creates a new coordinate region from the specified coordinate and span values.
- [`init(center:latitudinalMeters:longitudinalMeters:)`](mkcoordinateregion/init(center_latitudinalmeters_longitudinalmeters_)~331080.md) — Creates a new coordinate region from the specified coordinate and distance values.
- [`MKCoordinateSpanMake`](mkcoordinatespanmake.md) — Creates a new [`MKCoordinateSpan`](mkcoordinatespan.md) from the specified values.
- [`init(_:)`](mkmappoint/init(__)~00a2b9.md) — Creates the map point data structure that corresponds to the specified coordinate.
- [`MKMapPointMake`](mkmappointmake.md) — Creates a new map point structure from the specified values.
