---
title: "zPriority"
path: /documentation/mapkit/mkannotationview/zpriority
url: https://developer.apple.com/documentation/mapkit/mkannotationview/zpriority
kind: property
module: MapKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+"
---

# zPriority

*Instance Property*

The relative importance of the annotation view when in an unselected state with respect to its ordering along the z-axis.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+

```swift
var zPriority: MKAnnotationViewZPriority { get set }
```

## Discussion

The constant [`defaultUnselected`](../mkannotationviewzpriority/defaultunselected.md) is the default value for [`zPriority`](zpriority.md).

## See Also

### Setting the priority for display

- [`displayPriority`](displaypriority.md) — The display priority of the annotation view.
- [`MKFeatureDisplayPriority`](../mkfeaturedisplaypriority.md) — Constants that indicates the display priority for annotations.
- [`selectedZPriority`](selectedzpriority.md) — The relative importance of the annotation view when in a selected state with respect to its ordering along the z-axis.
- [`MKAnnotationViewZPriority`](../mkannotationviewzpriority.md) — Constants that indicates the priority for ordering overlapping annotation views.
