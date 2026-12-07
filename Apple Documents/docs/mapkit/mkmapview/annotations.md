---
title: "annotations"
path: /documentation/mapkit/mkmapview/annotations
url: https://developer.apple.com/documentation/mapkit/mkmapview/annotations
kind: property
module: MapKit
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# annotations

*Instance Property*

The annotations associated with the map view.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
var annotations: [any MKAnnotation] { get }
```

## Discussion

The objects in this array adopt the [`MKAnnotation`](../mkannotation.md) protocol. If the map view has no associated annotations, the value of this property is an empty array.

## See Also

### Annotating the map

- [`addAnnotation(_:)`](addannotation(__)~991ce9.md) — Adds the specified annotation to the map view.
- [`addAnnotations(_:)`](addannotations(__)~aff8fd.md) — Adds an array of annotation objects to the map view.
- [`removeAnnotation(_:)`](removeannotation(__)~862d68.md) — Removes the specified annotation object from the map view.
- [`removeAnnotations(_:)`](removeannotations(__)~27e34d.md) — Removes an array of annotation objects from the map view.
- [`annotations(in:)`](annotations(in_)~0eb53b.md) — Returns the annotation objects within the specified map rectangle.
