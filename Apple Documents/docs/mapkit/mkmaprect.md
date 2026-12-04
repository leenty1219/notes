---
title: "MKMapRect"
path: /documentation/mapkit/mkmaprect
url: https://developer.apple.com/documentation/mapkit/mkmaprect
kind: struct
module: MapKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# MKMapRect

*Structure*

A rectangular area on a two-dimensional map projection.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct MKMapRect
```

## Overview

If you project the curved surface of the globe onto a flat surface, what you get is a two-dimensional version of a map where longitude lines appear to be parallel. Such maps are often used to show the entire surface of the globe all at once. An `MKMapRect` data structure represents a rectangular area as seen on this two-dimensional map.

## Topics

### Creating a map rectangle

- [`init()`](mkmaprect/init().md) — Creates the rectangle with an empty region.
- [`init(origin:size:)`](mkmaprect/init(origin_size_)~c45e62.md) — Creates the map rectangle with the specified point and size.
- [`init(x:y:width:height:)`](mkmaprect/init(x_y_width_height_)~71188c.md) — Creates a new map rectangle structure from the specified values.
- [`init(_:)`](mkcoordinateregion/init(__)~00a2b9.md) — Returns the region that corresponds to the specified map rectangle.

### Getting standard map rectangles

- [`null`](mkmaprect/null.md) — The null map rectangle.
- [`world`](mkmaprect/world.md) — The map rectangle that represents the world in the two-dimensional map projection.

### Getting the rectangle coordinates

- [`origin`](mkmaprect/origin.md) — The origin point of the rectangle.
- [`size`](mkmaprect/size.md) — The width and height of the rectangle, starting from the origin point.

### Getting the boundaries

- [`minX`](mkmaprect/minx.md) — Returns the minimum x-axis value of the specified rectangle.
- [`minY`](mkmaprect/miny.md) — Returns the minimum y-axis value of the specified rectangle.
- [`midX`](mkmaprect/midx.md) — Returns the mid-point along the x-axis of the specified rectangle.
- [`midY`](mkmaprect/midy.md) — Returns the mid-point along the y-axis of the specified rectangle.
- [`maxX`](mkmaprect/maxx.md) — Returns the maximum x-axis value of the specified rectangle.
- [`maxY`](mkmaprect/maxy.md) — Returns the maximum y-axis value of the specified rectangle.
- [`width`](mkmaprect/width.md) — Returns the width of the map rectangle.
- [`height`](mkmaprect/height.md) — Returns the height of the map rectangle.

### Comparing rectangles

- [`isNull`](mkmaprect/isnull.md) — A Boolean value that indicates whether the specified rectangle is null.
- [`MKMapRectEqualToRect(_:_:)`](mkmaprectequaltorect(____)~d86c22.md) — Returns a Boolean value that indicates whether two map rectangles are equal.
- [`isEmpty`](mkmaprect/isempty.md) — A Boolean value that indicates whether the specified rectangle has no area.
- [`spans180thMeridian`](mkmaprect/spans180thmeridian.md) — A Boolean value that indicates whether the specified map rectangle crosses the 180th meridian.
- [`remainder`](mkmaprect/remainder.md) — A rectangle that represents the normalized portion of the specified rectangle that lies outside the world map boundaries.

### Intersecting the rectangle

- [`contains(_:)`](mkmaprect/contains(__)-79tjt~a8a138.md) — Returns a Boolean value that indicates whether the specified map point lies within the rectangle.
- [`contains(_:)`](mkmaprect/contains(__)-1z5oa~641652.md) — Returns a Boolean value that indicates whether one rectangle contains another.
- [`intersects(_:)`](mkmaprect/intersects(__)~05159f.md) — Returns a Boolean value that indicates whether two rectangles intersect each other.

### Modifying the rectangle

- [`union(_:)`](mkmaprect/union(__)~601923.md) — Returns a rectangle that represents the union of two rectangles.
- [`intersection(_:)`](mkmaprect/intersection(__)~702b8e.md) — Returns the rectangle that represents the intersection of two rectangles.
- [`insetBy(dx:dy:)`](mkmaprect/insetby(dx_dy_)~5084ca.md) — Returns the specified rectangle with an inset by the specified amounts.
- [`offsetBy(dx:dy:)`](mkmaprect/offsetby(dx_dy_)~360d0e.md) — Returns a rectangle with an origin point that shifts by the specified amount.
- [`MKMapRectDivide(_:_:_:_:_:)`](mkmaprectdivide(__________)~21df06.md) — Divides the specified rectangle into two smaller rectangles.

### Getting a description of the rectangle

- [`MKStringFromMapRect(_:)`](mkstringfrommaprect(__)~bb1e8b.md) — Returns a formatted string for the specified map rectangle.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Map coordinates

- [`MKCoordinateRegion`](mkcoordinateregion.md) — A rectangular geographic region that centers around a specific latitude and longitude.
- [`MKCoordinateSpan`](mkcoordinatespan.md) — The width and height of a map region.
- [`MKMapPoint`](mkmappoint.md) — A point on a two-dimensional map projection.
- [`MKMapSize`](mkmapsize.md) — Width and height information on a two-dimensional map projection.
- [`MKDistanceFormatter`](mkdistanceformatter.md) — A utility object that converts between a geographic distance and a string-based expression of that distance.
