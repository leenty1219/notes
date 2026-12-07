---
title: "MKAnnotationView.DragState"
path: /documentation/mapkit/mkannotationview/dragstate-swift.enum
url: https://developer.apple.com/documentation/mapkit/mkannotationview/dragstate-swift.enum
kind: enum
module: MapKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, visionOS 1.0+"
---

# MKAnnotationView.DragState

*Enumeration*

Constants that indicate the drag state of an annotation view.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, visionOS 1.0+

```swift
enum DragState
```

## Topics

### Constants

- [`MKAnnotationView.DragState.none`](dragstate-swift.enum/none.md) — An annotation view that doesn’t have a drag operation.
- [`MKAnnotationView.DragState.starting`](dragstate-swift.enum/starting.md) — An annotation view begins dragging.
- [`MKAnnotationView.DragState.dragging`](dragstate-swift.enum/dragging.md) — An annotation view is actively dragging.
- [`MKAnnotationView.DragState.canceling`](dragstate-swift.enum/canceling.md) — An annotation view cancels drag operation.
- [`MKAnnotationView.DragState.ending`](dragstate-swift.enum/ending.md) — An annotation view ends dragging.

### Initializers

- [`init(rawValue:)`](dragstate-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
