---
title: "annotation"
path: /documentation/mapkit/mkannotationview/annotation
url: https://developer.apple.com/documentation/mapkit/mkannotationview/annotation
kind: property
module: MapKit
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# annotation

*Instance Property*

The annotation object associated with the view.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
var annotation: (any MKAnnotation)? { get set }
```

## Discussion

Don’t change the value of this property directly. This property contains a non-`nil` value only while the annotation view is visible on the map. If the map view queues this annotation view and is waiting to reuse it, the value is `nil`.

## See Also

### Getting and setting attributes

- [`isEnabled`](isenabled.md) — A Boolean value that indicates whether the annotation is in an enabled state.
- [`image`](image.md) — The image the annotation view displays.
- [`isHighlighted`](ishighlighted.md) — A Boolean value that indicates whether the map view highlights the annotation view.
- [`centerOffset`](centeroffset.md) — The offset (in points) at which to display the view.
- [`calloutOffset`](calloutoffset.md) — The offset (in points) at which to place the callout.
- [`reuseIdentifier`](reuseidentifier.md) — The string that identifies that the annotation view is reusable.
