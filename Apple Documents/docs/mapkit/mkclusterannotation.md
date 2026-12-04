---
title: "MKClusterAnnotation"
path: /documentation/mapkit/mkclusterannotation
url: https://developer.apple.com/documentation/mapkit/mkclusterannotation
kind: class
module: MapKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# MKClusterAnnotation

*Class*

An annotation that groups two or more distinct annotations into a single entity.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
class MKClusterAnnotation
```

## Overview

A cluster annotation object stands in for the group of annotations. Cluster views promote legibility of the underlying annotations by displaying a single annotation that takes it’s title from one annotation and includes a subtitle that indicates how many additional annotations belong to the group.

MapKit automatically creates cluster annotations when two or more annotation views group too closely together on the map surface. To customize the cluster annotations that display on your map, implement the [`mapView(_:clusterAnnotationForMemberAnnotations:)`](mkmapviewdelegate/mapview(__clusterannotationformemberannotations_)~6e7172.md) method in your map’s delegate.

## Topics

### Creating a cluster annotation

- [`init(memberAnnotations:)`](mkclusterannotation/init(memberannotations_)~1c2a8b.md) — Creates a cluster annotation with the specified individual annotations.

### Getting the cluster attributes

- [`title`](mkclusterannotation/title.md) — The title string to display for the group of annotations.
- [`subtitle`](mkclusterannotation/subtitle.md) — The subtitle string to display for the group of annotations.

### Getting the annotations

- [`memberAnnotations`](mkclusterannotation/memberannotations.md) — The annotations that the cluster contains.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`MKAnnotation`](mkannotation.md) — An interface for associating your content with a specific map location.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Grouped annotations

- [Decluttering a Map with MapKit Annotation Clustering](decluttering-a-map-with-mapkit-annotation-clustering.md) — Enhance the readability of a map by replacing overlapping annotations with a clustering annotation view.
