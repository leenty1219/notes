---
title: "selectedAnnotations"
path: /documentation/mapkit/mkmapview/selectedannotations
url: https://developer.apple.com/documentation/mapkit/mkmapview/selectedannotations
kind: property
module: MapKit
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# selectedAnnotations

*Instance Property*

The selected annotations.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
var selectedAnnotations: [any MKAnnotation] { get set }
```

## Discussion

Assigning a new array to this property selects only the first annotation in the array.

## See Also

### Managing annotation selections

- [`annotationVisibleRect`](annotationvisiblerect.md) — The visible rectangle where the map is displaying annotation views.
- [`selectAnnotation(_:animated:)`](selectannotation(__animated_)~e93cb1.md) — Selects the specified annotation and displays a callout view for it.
- [`deselectAnnotation(_:animated:)`](deselectannotation(__animated_)~f3c340.md) — Deselects the specified annotation and hides its callout view.
