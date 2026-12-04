---
title: "MapPolyline"
path: /documentation/mapkit/mappolyline
url: https://developer.apple.com/documentation/mapkit/mappolyline
kind: struct
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# MapPolyline

*Structure*

An open polygon overlay consisting of one or more connected line segments.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
struct MapPolyline
```

## Overview

Use this view to create map polylines instances in the closure you provide to the `content` parameter in the [`Map`](map.md) initializers.

## Topics

### Creating a polyline

- [`init(_:)`](mappolyline/init(__)-93u7w~1615fe.md) — Creates a polyline from polyline you provide.
- [`init(_:)`](mappolyline/init(__)-5p2kx~7826be.md) — Creates a polyline that traces the route you provide.
- [`init(coordinates:contourStyle:)`](mappolyline/init(coordinates_contourstyle_)~30c4f6.md) — Creates a polyline that traces a path between the given coordinates using the specifed contour style.
- [`init(points:contourStyle:)`](mappolyline/init(points_contourstyle_)~895187.md) — Creates a new polyline that traces a path between the provided points using the specifed contour style.

### Styling the polyline

- [`stroke(_:lineWidth:)`](mapcontent/stroke(__linewidth_)~a42702.md) — Applies the given shape style to drawn map overlays using the line width you specify.
- [`stroke(_:style:)`](mapcontent/stroke(__style_)~d5a032.md) — Applies the given shape style to drawn map overlays using the stroke style you specify.
- [`stroke(lineWidth:)`](mapcontent/stroke(linewidth_)~53dcda.md) — Applies the given stoke drawn map overlays using the line width you specify.
- [`strokeStyle(style:)`](mapcontent/strokestyle(style_)~9ddd22.md) — Applies the given stroke style to drawn map overlays.
- [`MapPolyline.ContourStyle`](mappolyline/contourstyle.md) — Values that define how MapKit styles lines to represent the contour of the Earth.

### Setting the overlay level

- [`mapOverlayLevel(level:)`](mapcontent/mapoverlaylevel(level_)~fc00e9.md) — Specifies the position of overlays relative to other map content.

### Type aliases

- [`Body`](mapcontent/body-swift.associatedtype.md) — The content and behavior of the view.

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`MapContent`](mapcontent.md) — A protocol used to construct map content such as controls, markers, and annotations.

## See Also

### Annotations and overlays

- [`Annotation`](annotation.md) — A customizable annotation used to indicate a location on a map.
- [`MapCircle`](mapcircle.md) — A circular overlay with a configurable radius that you center on a geographic coordinate.
- [`MapPolygon`](mappolygon.md) — A closed polygon overlay.
- [`Marker`](marker.md) — A balloon-shaped annotation that marks a map location.
- [`UserAnnotation`](userannotation.md) — Displays the person’s current location on the map.
