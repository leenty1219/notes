---
title: "addAnnotation(_:)"
path: /documentation/mapkit/mkmapview/addannotation(_:)
url: https://developer.apple.com/documentation/mapkit/mkmapview/addannotation(_:)
kind: method
module: MapKit
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# addAnnotation(_:)

*Instance Method*

Adds the specified annotation to the map view.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
func addAnnotation(_ annotation: any MKAnnotation)
```

## Parameters

- `annotation`: The annotation object to add to the receiver. This object must conform to the [`MKAnnotation`](../mkannotation.md) protocol. The map view retains the specified object.

## See Also

### Annotating the map

- [`annotations`](annotations.md) — The annotations associated with the map view.
- [`addAnnotations(_:)`](addannotations(__)~aff8fd.md) — Adds an array of annotation objects to the map view.
- [`removeAnnotation(_:)`](removeannotation(__)~862d68.md) — Removes the specified annotation object from the map view.
- [`removeAnnotations(_:)`](removeannotations(__)~27e34d.md) — Removes an array of annotation objects from the map view.
- [`annotations(in:)`](annotations(in_)~0eb53b.md) — Returns the annotation objects within the specified map rectangle.
