---
title: "addAnnotations(_:)"
path: /documentation/mapkit/mkmapview/addannotations(_:)
url: https://developer.apple.com/documentation/mapkit/mkmapview/addannotations(_:)
kind: method
module: MapKit
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# addAnnotations(_:)

*Instance Method*

Adds an array of annotation objects to the map view.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
func addAnnotations(_ annotations: [any MKAnnotation])
```

## Parameters

- `annotations`: An array of annotation objects. Each object in the array must conform to the [`MKAnnotation`](../mkannotation.md) protocol. The map view retains the individual annotation objects.

## See Also

### Annotating the map

- [`annotations`](annotations.md) — The annotations associated with the map view.
- [`addAnnotation(_:)`](addannotation(__)~991ce9.md) — Adds the specified annotation to the map view.
- [`removeAnnotation(_:)`](removeannotation(__)~862d68.md) — Removes the specified annotation object from the map view.
- [`removeAnnotations(_:)`](removeannotations(__)~27e34d.md) — Removes an array of annotation objects from the map view.
- [`annotations(in:)`](annotations(in_)~0eb53b.md) — Returns the annotation objects within the specified map rectangle.
