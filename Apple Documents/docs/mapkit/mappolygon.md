---
title: "MapPolygon"
path: /documentation/mapkit/mappolygon
url: https://developer.apple.com/documentation/mapkit/mappolygon
kind: struct
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# MapPolygon

*Structure*

A closed polygon overlay.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
struct MapPolygon
```

## Overview

Use this view to create map polygons instances in the closure you provide to the `content` parameter in the [`Map`](map.md) initializers.

## Topics

### Creating a map polygon

- [`init(coordinates:)`](mappolygon/init(coordinates_)~a44806.md) — Creates a polygon from a list of coordinates you provide.
- [`init(points:)`](mappolygon/init(points_)~12dd5b.md) — Creates a polygon from a list of map points.
- [`init(_:)`](mappolygon/init(__)~00a2b9.md) — Creates a polygon from the polygon you provide.

### Styling the polygon

- [`foregroundStyle(_:)`](mapcontent/foregroundstyle(__)~a58dea.md) — Specifies the shape style used to fill content in drawing map overlays.
- [`stroke(_:lineWidth:)`](mapcontent/stroke(__linewidth_)~a42702.md) — Applies the given shape style to drawn map overlays using the line width you specify.
- [`stroke(_:style:)`](mapcontent/stroke(__style_)~d5a032.md) — Applies the given shape style to drawn map overlays using the stroke style you specify.
- [`stroke(lineWidth:)`](mapcontent/stroke(linewidth_)~53dcda.md) — Applies the given stoke drawn map overlays using the line width you specify.
- [`strokeStyle(style:)`](mapcontent/strokestyle(style_)~9ddd22.md) — Applies the given stroke style to drawn map overlays.
- [`tint(_:)`](mapcontent/tint(__)~6a3e35.md) — The tint shape style to apply to map content.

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
- [`MapPolyline`](mappolyline.md) — An open polygon overlay consisting of one or more connected line segments.
- [`Marker`](marker.md) — A balloon-shaped annotation that marks a map location.
- [`UserAnnotation`](userannotation.md) — Displays the person’s current location on the map.
