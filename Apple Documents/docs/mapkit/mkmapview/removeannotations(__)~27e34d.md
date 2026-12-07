---
title: "removeAnnotations(_:)"
path: /documentation/mapkit/mkmapview/removeannotations(_:)
url: https://developer.apple.com/documentation/mapkit/mkmapview/removeannotations(_:)
kind: method
module: MapKit
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# removeAnnotations(_:)

*Instance Method*

Removes an array of annotation objects from the map view.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
func removeAnnotations(_ annotations: [any MKAnnotation])
```

## Parameters

- `annotations`: The array of annotations to remove. Objects in the array need to conform to the [`MKAnnotation`](../mkannotation.md) protocol.

## Discussion

If any annotation object in the array has an associated annotation view, and if that view has a reuse identifier, this method removes the annotation view and queues it internally for later reuse. You can retrieve queued annotation views (and associate them with new annotations) using the [`dequeueReusableAnnotationView(withIdentifier:)`](dequeuereusableannotationview(withidentifier_)~49fb2e.md) method.

Removing annotation objects disassociates them from the map view entirely, preventing the map view from displaying them on the map. Typically, you call this method only when you want to hide or delete the specified annotations.

## See Also

### Annotating the map

- [`annotations`](annotations.md) — The annotations associated with the map view.
- [`addAnnotation(_:)`](addannotation(__)~991ce9.md) — Adds the specified annotation to the map view.
- [`addAnnotations(_:)`](addannotations(__)~aff8fd.md) — Adds an array of annotation objects to the map view.
- [`removeAnnotation(_:)`](removeannotation(__)~862d68.md) — Removes the specified annotation object from the map view.
- [`annotations(in:)`](annotations(in_)~0eb53b.md) — Returns the annotation objects within the specified map rectangle.
