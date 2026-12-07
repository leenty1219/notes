---
title: "isEnabled"
path: /documentation/mapkit/mkannotationview/isenabled
url: https://developer.apple.com/documentation/mapkit/mkannotationview/isenabled
kind: property
module: MapKit
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# isEnabled

*Instance Property*

A Boolean value that indicates whether the annotation is in an enabled state.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
var isEnabled: Bool { get set }
```

## Discussion

The default value of this property is [`true`](../../swift/true.md). If the value of this property is [`false`](../../swift/false.md), the annotation view ignores touch events and isn’t selectable. Subclasses may also display the annotation contents differently depending on the value of this property.

## See Also

### Getting and setting attributes

- [`image`](image.md) — The image the annotation view displays.
- [`isHighlighted`](ishighlighted.md) — A Boolean value that indicates whether the map view highlights the annotation view.
- [`annotation`](annotation.md) — The annotation object associated with the view.
- [`centerOffset`](centeroffset.md) — The offset (in points) at which to display the view.
- [`calloutOffset`](calloutoffset.md) — The offset (in points) at which to place the callout.
- [`reuseIdentifier`](reuseidentifier.md) — The string that identifies that the annotation view is reusable.
