---
title: "isDraggable"
path: /documentation/mapkit/mkannotationview/isdraggable
url: https://developer.apple.com/documentation/mapkit/mkannotationview/isdraggable
kind: property
module: MapKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, visionOS 1.0+"
---

# isDraggable

*Instance Property*

A Boolean value that indicates whether the annotation view is draggable.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, visionOS 1.0+

```swift
var isDraggable: Bool { get set }
```

## Discussion

Setting this property to [`true`](../../swift/true.md) makes an annotation draggable by the user. If [`true`](../../swift/true.md), the associated annotation object needs to also implement the [`setCoordinate:`](../mkannotation/setcoordinate_~53fd6f.md) method. The default value of this property is [`false`](../../swift/false.md).

Setting this property to [`true`](../../swift/true.md) lets the map view know that the annotation is draggable. You can’t conditionalize drag operations by attempting to stop an operation the user initiates. Doing so can lead to undefined behavior. After it begins, the drag operation needs to continue to completion.

## See Also

### Supporting drag operations

- [`setDragState(_:animated:)`](setdragstate(__animated_)~b0bcb7.md) — Sets the drag state for the annotation view.
- [`dragState`](dragstate-swift.property.md) — The drag state of the annotation view.
