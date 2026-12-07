---
title: "MapCircle"
path: /documentation/mapkit/mapcircle
url: https://developer.apple.com/documentation/mapkit/mapcircle
kind: struct
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# MapCircle

*Structure*

A circular overlay with a configurable radius that you center on a geographic coordinate.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
struct MapCircle
```

## Overview

Use this view to create circular overlays in the closure you provide to the `content` parameter in [`Map`](map.md) initializers.

## Topics

### Creating a map circle

- [`init(_:)`](mapcircle/init(__)~00a2b9.md) — Creates a circle overlay from an existing map circle object.
- [`init(center:radius:)`](mapcircle/init(center_radius_)~78798a.md) — Creates a circle with the center coordinate and radius you specify.
- [`init(mapRect:)`](mapcircle/init(maprect_)~1e73b4.md) — Creates the largest possible circle centered within the given map rectangle.

### Styling the circle

- [`foregroundStyle(_:)`](mapcontent/foregroundstyle(__)~a58dea.md) — Specifies the shape style used to fill content in drawing map overlays.
- [`stroke(_:lineWidth:)`](mapcontent/stroke(__linewidth_)~a42702.md) — Applies the given shape style to drawn map overlays using the line width you specify.
- [`stroke(_:style:)`](mapcontent/stroke(__style_)~d5a032.md) — Applies the given shape style to drawn map overlays using the stroke style you specify.
- [`stroke(lineWidth:)`](mapcontent/stroke(linewidth_)~53dcda.md) — Applies the given stoke drawn map overlays using the line width you specify.
- [`strokeStyle(style:)`](mapcontent/strokestyle(style_)~9ddd22.md) — Applies the given stroke style to drawn map overlays.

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
- [`MapPolygon`](mappolygon.md) — A closed polygon overlay.
- [`MapPolyline`](mappolyline.md) — An open polygon overlay consisting of one or more connected line segments.
- [`Marker`](marker.md) — A balloon-shaped annotation that marks a map location.
- [`UserAnnotation`](userannotation.md) — Displays the person’s current location on the map.
