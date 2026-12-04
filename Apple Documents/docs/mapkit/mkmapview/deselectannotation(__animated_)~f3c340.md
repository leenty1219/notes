---
title: "deselectAnnotation(_:animated:)"
path: /documentation/mapkit/mkmapview/deselectannotation(_:animated:)
url: https://developer.apple.com/documentation/mapkit/mkmapview/deselectannotation(_:animated:)
kind: method
module: MapKit
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# deselectAnnotation(_:animated:)

*Instance Method*

Deselects the specified annotation and hides its callout view.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
func deselectAnnotation(_ annotation: (any MKAnnotation)?, animated: Bool)
```

## Parameters

- `annotation`: The annotation object to deselect.
- `animated`: If [`true`](../../swift/true.md), the map view animates the callout view offscreen.

## See Also

### Managing annotation selections

- [`annotationVisibleRect`](annotationvisiblerect.md) — The visible rectangle where the map is displaying annotation views.
- [`selectedAnnotations`](selectedannotations.md) — The selected annotations.
- [`selectAnnotation(_:animated:)`](selectannotation(__animated_)~e93cb1.md) — Selects the specified annotation and displays a callout view for it.
