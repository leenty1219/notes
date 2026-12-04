---
title: "MKOverlay"
path: /documentation/mapkit/mkoverlay
url: https://developer.apple.com/documentation/mapkit/mkoverlay
kind: protocol
module: MapKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# MKOverlay

*Protocol*

An interface for associating content with a specific map region.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
protocol MKOverlay : MKAnnotation
```

## Overview

*Overlay objects* are data objects that define the geographic data to cover. MapKit defines several concrete classes that adopt this protocol and define standard shapes like rectangles, circles, and polygons. You might use overlays to define the geographic boundaries of a national park or trace a bus route along city streets. You add an overlay to your map view by calling its [`addOverlay(_:)`](mkmapview/addoverlay(__)~e8830c.md) method or any other map view method for adding overlays to the map. When the overlay’s region intersects the visible portion of the map, the map view calls the [`mapView(_:rendererFor:)`](mkmapviewdelegate/mapview(__rendererfor_)~e80e50.md) method of its delegate to obtain the renderer object responsible for drawing the overlay.

If you add an overlay to a map view as an annotation, instead of adding it as an overlay, the map view treats your overlay as an annotation. Specifically, it displays your overlay only when its [`coordinate`](mkoverlay/coordinate.md) is in the visible map region, rather than displaying the overlay when any portion of its covered area is visible.

## Topics

### Describing the overlay geometry

- [`coordinate`](mkoverlay/coordinate.md) — The approximate center point of the overlay area.
- [`boundingMapRect`](mkoverlay/boundingmaprect.md) — The projected rectangle that encompasses the overlay.

### Determining map intersections

- [`intersects(_:)`](mkoverlay/intersects(__)~05159f.md) — Returns a Boolean value that indicates whether the specified rectangle intersects the overlay’s shape.

### Optimizing map rendering

- [`canReplaceMapContent()`](mkoverlay/canreplacemapcontent().md) — Returns a Boolean value that indicates whether the overlay content replaces the underlying map content.

## Relationships

### Inherits From

- [`MKAnnotation`](mkannotation.md) — An interface for associating your content with a specific map location.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

### Conforming Types

- [`MKCircle`](mkcircle.md) — A circular overlay with a configurable radius that you center on a geographic coordinate.
- [`MKGeodesicPolyline`](mkgeodesicpolyline.md) — An open polygon overlay consisting of line segments that follow the contours of the Earth to create the shortest path between the specified points.
- [`MKMultiPolygon`](mkmultipolygon.md) — A collection of multiple closed polygon overlays.
- [`MKMultiPolyline`](mkmultipolyline.md) — A collection of multipolyline shapes, each consisting of one or more connected line segments.
- [`MKPolygon`](mkpolygon.md) — A closed polygon overlay.
- [`MKPolyline`](mkpolyline.md) — An open polygon overlay consisting of one or more connected line segments.
- [`MKTileOverlay`](mktileoverlay.md) — An overlay that covers an area of the map with tiles of bitmap images.

## See Also

### Shared behavior

- [`MKOverlayRenderer`](mkoverlayrenderer.md) — The shared infrastructure for drawing overlays on the map surface.
- [`MKShape`](mkshape.md) — An abstract class that defines the basic properties for all shape-based overlay objects.
- [`MKMultiPoint`](mkmultipoint.md) — An abstract class that defines the common behavior that open and closed polygon overlays share.
- [`MKPlacemark`](mkplacemark.md) — A user-friendly description of a location on the map. *(deprecated)*
