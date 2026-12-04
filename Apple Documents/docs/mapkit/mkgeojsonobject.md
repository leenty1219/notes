---
title: "MKGeoJSONObject"
path: /documentation/mapkit/mkgeojsonobject
url: https://developer.apple.com/documentation/mapkit/mkgeojsonobject
kind: protocol
module: MapKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# MKGeoJSONObject

*Protocol*

Objects that the GeoJSON decoder can return.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
protocol MKGeoJSONObject : NSObjectProtocol
```

## Overview

Classes that conform to this protocol represent the types that the GeoJSON decoder can return.

There’s no reason to create your own classes that conform to this protocol; only MapKit can define classes that the GeoJSON decoder uses.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

### Conforming Types

- [`MKGeoJSONFeature`](mkgeojsonfeature.md) — The decoded representation of a GeoJSON feature.
- [`MKGeodesicPolyline`](mkgeodesicpolyline.md) — An open polygon overlay consisting of line segments that follow the contours of the Earth to create the shortest path between the specified points.
- [`MKMultiPoint`](mkmultipoint.md) — An abstract class that defines the common behavior that open and closed polygon overlays share.
- [`MKMultiPolygon`](mkmultipolygon.md) — A collection of multiple closed polygon overlays.
- [`MKMultiPolyline`](mkmultipolyline.md) — A collection of multipolyline shapes, each consisting of one or more connected line segments.
- [`MKPointAnnotation`](mkpointannotation.md) — A string-based piece of location-specific data that you apply to a specific point on a map.
- [`MKPolygon`](mkpolygon.md) — A closed polygon overlay.
- [`MKPolyline`](mkpolyline.md) — An open polygon overlay consisting of one or more connected line segments.

## See Also

### Geographical features

- [Displaying an Indoor Map](displaying-an-indoor-map.md) — Use the Indoor Mapping Data Format (IMDF) to show an indoor map with custom overlays and points of interest.
- [`MKGeoJSONDecoder`](mkgeojsondecoder.md) — An object that decodes GeoJSON objects into MapKit types.
- [`MKGeoJSONFeature`](mkgeojsonfeature.md) — The decoded representation of a GeoJSON feature.
