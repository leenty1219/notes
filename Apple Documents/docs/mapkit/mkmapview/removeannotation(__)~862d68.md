---
title: "removeAnnotation(_:)"
path: /documentation/mapkit/mkmapview/removeannotation(_:)
url: https://developer.apple.com/documentation/mapkit/mkmapview/removeannotation(_:)
kind: method
module: MapKit
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# removeAnnotation(_:)

*Instance Method*

Removes the specified annotation object from the map view.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
func removeAnnotation(_ annotation: any MKAnnotation)
```

## Parameters

- `annotation`: The annotation object to remove. This object needs to conform to the [`MKAnnotation`](../mkannotation.md) protocol.

## Discussion

If the annotation is associated with an annotation view, and that view has a reuse identifier, this method removes the annotation view and queues it internally for later reuse. You can retrieve queued annotation views (and associate them with new annotations) using the [`dequeueReusableAnnotationView(withIdentifier:)`](dequeuereusableannotationview(withidentifier_)~49fb2e.md) method.

Removing an annotation object disassociates it from the map view entirely, preventing the map view from displaying it on the map. Typically, you call this method only when you want to hide or delete a specified annotation.

## See Also

### Annotating the map

- [`annotations`](annotations.md) — The annotations associated with the map view.
- [`addAnnotation(_:)`](addannotation(__)~991ce9.md) — Adds the specified annotation to the map view.
- [`addAnnotations(_:)`](addannotations(__)~aff8fd.md) — Adds an array of annotation objects to the map view.
- [`removeAnnotations(_:)`](removeannotations(__)~27e34d.md) — Removes an array of annotation objects from the map view.
- [`annotations(in:)`](annotations(in_)~0eb53b.md) — Returns the annotation objects within the specified map rectangle.
