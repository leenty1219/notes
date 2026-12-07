---
title: "MKAnnotation"
path: /documentation/mapkit/mkannotation
url: https://developer.apple.com/documentation/mapkit/mkannotation
kind: protocol
module: MapKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# MKAnnotation

*Protocol*

An interface for associating your content with a specific map location.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
protocol MKAnnotation : NSObjectProtocol
```

## Overview

An object that adopts this protocol manages the data that you want to display on the map surface. It doesn’t provide the visual representation that the map displays. Instead, your map view’s delegate provides the [`MKAnnotationView`](mkannotationview.md) objects necessary to display the content of your annotations. When you want to display content at a specific point on the map, add an annotation object to the map view. When the annotation’s [`coordinate`](mkannotation/coordinate.md) is visible on the map, the map view asks its delegate to provide an appropriate view to display any content associated with the annotation. You implement the [`mapView(_:viewFor:)`](mkmapviewdelegate/mapview(__viewfor_)-8humz~3197c9.md) method of the delegate to provide that view.

An object that adopts this protocol needs to implement the [`coordinate`](mkannotation/coordinate.md) property. The other methods of this protocol are optional.

## Topics

### Position attributes

- [`coordinate`](mkannotation/coordinate.md) — The center point (specified as a map coordinate) of the annotation.

### Title attributes

- [`title`](mkannotation/title.md) — The string containing the annotation’s title.
- [`subtitle`](mkannotation/subtitle.md) — The string containing the annotation’s subtitle.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

### Inherited By

- [`MKOverlay`](mkoverlay.md) — An interface for associating content with a specific map region.

### Conforming Types

- [`MKCircle`](mkcircle.md) — A circular overlay with a configurable radius that you center on a geographic coordinate.
- [`MKClusterAnnotation`](mkclusterannotation.md) — An annotation that groups two or more distinct annotations into a single entity.
- [`MKGeodesicPolyline`](mkgeodesicpolyline.md) — An open polygon overlay consisting of line segments that follow the contours of the Earth to create the shortest path between the specified points.
- [`MKMapFeatureAnnotation`](mkmapfeatureannotation.md) — A class that describes an annotation element on the map’s display such as a point of interest, territorial boundary, or physical feature.
- [`MKMapItemAnnotation`](mkmapitemannotation.md) — An annotation that represents a map item
- [`MKMultiPoint`](mkmultipoint.md) — An abstract class that defines the common behavior that open and closed polygon overlays share.
- [`MKMultiPolygon`](mkmultipolygon.md) — A collection of multiple closed polygon overlays.
- [`MKMultiPolyline`](mkmultipolyline.md) — A collection of multipolyline shapes, each consisting of one or more connected line segments.
- [`MKPlacemark`](mkplacemark.md) — A user-friendly description of a location on the map. *(deprecated)*
- [`MKPointAnnotation`](mkpointannotation.md) — A string-based piece of location-specific data that you apply to a specific point on a map.
- [`MKPolygon`](mkpolygon.md) — A closed polygon overlay.
- [`MKPolyline`](mkpolyline.md) — An open polygon overlay consisting of one or more connected line segments.
- [`MKShape`](mkshape.md) — An abstract class that defines the basic properties for all shape-based overlay objects.
- [`MKTileOverlay`](mktileoverlay.md) — An overlay that covers an area of the map with tiles of bitmap images.
- [`MKUserLocation`](mkuserlocation.md) — An annotation that reflects the user’s location on the map.

## See Also

### Shared behavior

- [`MKPlacemark`](mkplacemark.md) — A user-friendly description of a location on the map. *(deprecated)*
- [`MKAnnotationView`](mkannotationview.md) — The visual representation of one of your annotation objects.
