---
title: "MKAnnotationView.DragState.none"
path: /documentation/mapkit/mkannotationview/dragstate-swift.enum/none
url: https://developer.apple.com/documentation/mapkit/mkannotationview/dragstate-swift.enum/none
kind: case
module: MapKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, visionOS 1.0+"
---

# MKAnnotationView.DragState.none

*Case*

An annotation view that doesn’t have a drag operation.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, visionOS 1.0+

```swift
case none
```

## Discussion

The view isn’t involved in a drag operation. The annotation view is responsible for returning itself to this state when a drag ends or cancels.

## See Also

### Constants

- [`MKAnnotationView.DragState.starting`](starting.md) — An annotation view begins dragging.
- [`MKAnnotationView.DragState.dragging`](dragging.md) — An annotation view is actively dragging.
- [`MKAnnotationView.DragState.canceling`](canceling.md) — An annotation view cancels drag operation.
- [`MKAnnotationView.DragState.ending`](ending.md) — An annotation view ends dragging.
