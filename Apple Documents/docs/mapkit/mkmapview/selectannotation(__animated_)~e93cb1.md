---
title: "selectAnnotation(_:animated:)"
path: /documentation/mapkit/mkmapview/selectannotation(_:animated:)
url: https://developer.apple.com/documentation/mapkit/mkmapview/selectannotation(_:animated:)
kind: method
module: MapKit
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# selectAnnotation(_:animated:)

*Instance Method*

Selects the specified annotation and displays a callout view for it.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
func selectAnnotation(_ annotation: any MKAnnotation, animated: Bool)
```

## Parameters

- `annotation`: The annotation object to select.
- `animated`: If [`true`](../../swift/true.md), the map view animates the callout view into position.

## Discussion

If the specified annotation isn’t onscreen, and, therefore, doesn’t have an associated annotation view, this method has no effect.

## See Also

### Managing annotation selections

- [`annotationVisibleRect`](annotationvisiblerect.md) — The visible rectangle where the map is displaying annotation views.
- [`selectedAnnotations`](selectedannotations.md) — The selected annotations.
- [`deselectAnnotation(_:animated:)`](deselectannotation(__animated_)~f3c340.md) — Deselects the specified annotation and hides its callout view.
