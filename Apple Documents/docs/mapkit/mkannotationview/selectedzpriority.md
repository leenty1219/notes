---
title: "selectedZPriority"
path: /documentation/mapkit/mkannotationview/selectedzpriority
url: https://developer.apple.com/documentation/mapkit/mkannotationview/selectedzpriority
kind: property
module: MapKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+"
---

# selectedZPriority

*Instance Property*

The relative importance of the annotation view when in a selected state with respect to its ordering along the z-axis.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+

```swift
var selectedZPriority: MKAnnotationViewZPriority { get set }
```

## Discussion

The constant [`defaultSelected`](../mkannotationviewzpriority/defaultselected.md) is the default value for [`selectedZPriority`](selectedzpriority.md).

## See Also

### Setting the priority for display

- [`displayPriority`](displaypriority.md) — The display priority of the annotation view.
- [`MKFeatureDisplayPriority`](../mkfeaturedisplaypriority.md) — Constants that indicates the display priority for annotations.
- [`zPriority`](zpriority.md) — The relative importance of the annotation view when in an unselected state with respect to its ordering along the z-axis.
- [`MKAnnotationViewZPriority`](../mkannotationviewzpriority.md) — Constants that indicates the priority for ordering overlapping annotation views.
