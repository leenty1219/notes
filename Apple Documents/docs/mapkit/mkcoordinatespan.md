---
title: "MKCoordinateSpan"
path: /documentation/mapkit/mkcoordinatespan
url: https://developer.apple.com/documentation/mapkit/mkcoordinatespan
kind: struct
module: MapKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# MKCoordinateSpan

*Structure*

The width and height of a map region.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct MKCoordinateSpan
```

## Overview

You use the delta values in this structure to indicate the desired zoom level of the map, with smaller delta values corresponding to a higher zoom level.

## Topics

### Creating a coordinate span

- [`init()`](mkcoordinatespan/init().md) — Creates a coordinate span that represents a width and height on a map.
- [`init(latitudeDelta:longitudeDelta:)`](mkcoordinatespan/init(latitudedelta_longitudedelta_)~985faf.md) — Creates a new [`MKCoordinateSpan`](mkcoordinatespan.md) from the specified values.

### Getting the span coordinates

- [`latitudeDelta`](mkcoordinatespan/latitudedelta.md) — The amount of north-to-south distance (measured in degrees) to display on the map.
- [`longitudeDelta`](mkcoordinatespan/longitudedelta.md) — The amount of east-to-west distance (measured in degrees) to display for the map region.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Map coordinates

- [`MKCoordinateRegion`](mkcoordinateregion.md) — A rectangular geographic region that centers around a specific latitude and longitude.
- [`MKMapRect`](mkmaprect.md) — A rectangular area on a two-dimensional map projection.
- [`MKMapPoint`](mkmappoint.md) — A point on a two-dimensional map projection.
- [`MKMapSize`](mkmapsize.md) — Width and height information on a two-dimensional map projection.
- [`MKDistanceFormatter`](mkdistanceformatter.md) — A utility object that converts between a geographic distance and a string-based expression of that distance.
