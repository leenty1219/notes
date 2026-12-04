---
title: "MKCoordinateRegionMake"
path: /documentation/mapkit/mkcoordinateregionmake
url: https://developer.apple.com/documentation/mapkit/mkcoordinateregionmake
kind: func
module: MapKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# MKCoordinateRegionMake

*Function*

Creates a new coordinate region from the specified coordinate and span values.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
static MKCoordinateRegion MKCoordinateRegionMake(CLLocationCoordinate2D centerCoordinate, MKCoordinateSpan span);
```

## Parameters

- `centerCoordinate`: The center point of the region.
- `span`: The horizontal and vertical span representing the amount of map to display. The size of the span also reflects the current zoom level.

## Return Value

A region with the specified values.

## See Also

### Functions

- [`init(center:latitudinalMeters:longitudinalMeters:)`](mkcoordinateregion/init(center_latitudinalmeters_longitudinalmeters_)~331080.md) — Creates a new coordinate region from the specified coordinate and distance values.
- [`MKCoordinateSpanMake`](mkcoordinatespanmake.md) — Creates a new [`MKCoordinateSpan`](mkcoordinatespan.md) from the specified values.
- [`init(_:)`](mkmappoint/init(__)~00a2b9.md) — Creates the map point data structure that corresponds to the specified coordinate.
- [`MKMapPointMake`](mkmappointmake.md) — Creates a new map point structure from the specified values.
- [`MKMapSizeMake`](mkmapsizemake.md) — Creates a new map size structure from the specified values.
