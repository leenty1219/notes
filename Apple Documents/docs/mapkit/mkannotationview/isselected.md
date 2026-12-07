---
title: "isSelected"
path: /documentation/mapkit/mkannotationview/isselected
url: https://developer.apple.com/documentation/mapkit/mkannotationview/isselected
kind: property
module: MapKit
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# isSelected

*Instance Property*

A Boolean value that indicates whether the annotation view is in a selected state.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
var isSelected: Bool { get set }
```

## Discussion

Don’t set the value of this property directly. If the property contains [`true`](../../swift/true.md), the annotation view is displaying a callout.

## See Also

### Managing the selection state

- [`setSelected(_:animated:)`](setselected(__animated_)~52d24e.md) — Sets the selection state of the annotation view.
