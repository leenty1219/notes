---
title: "DepthAlignment"
path: /documentation/swiftui/depthalignment
url: https://developer.apple.com/documentation/swiftui/depthalignment
kind: struct
module: SwiftUI
platforms: "visionOS 1.0+"
---

# DepthAlignment

*Structure*

An alignment position along the depth axis.

**Availability:** visionOS 1.0+

```swift
@frozen struct DepthAlignment
```

## Topics

### Getting guides

- [`back`](depthalignment/back.md) — A guide marking the bottom edge of the view.
- [`center`](depthalignment/center.md) — A guide marking the vertical center of the view.
- [`front`](depthalignment/front.md) — A guide marking the top edge of the view.

### Initializers

- [`init(_:)`](depthalignment/init(__)~00a2b9.md)

### Instance Methods

- [`combineExplicit(_:)`](depthalignment/combineexplicit(__)~3f6206.md)

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Aligning views

- [Aligning views within a stack](aligning-views-within-a-stack.md) — Position views inside a stack using alignment guides.
- [Aligning views across stacks](aligning-views-across-stacks.md) — Create a custom alignment and use it to align views across multiple stacks.
- [`alignmentGuide(_:computeValue:)`](view/alignmentguide(__computevalue_)~9268f9.md) — Sets the view’s horizontal alignment.
- [`Alignment`](alignment.md) — An alignment in both axes.
- [`HorizontalAlignment`](horizontalalignment.md) — An alignment position along the horizontal axis.
- [`VerticalAlignment`](verticalalignment.md) — An alignment position along the vertical axis.
- [`AlignmentID`](alignmentid.md) — A type that you use to create custom alignment guides.
- [`ViewDimensions`](viewdimensions.md) — A view’s size and alignment guides in its own coordinate space.
- [`ViewDimensions3D`](viewdimensions3d.md) — A view’s 3D size and alignment guides in its own coordinate space.
- [`SpatialContainer`](spatialcontainer.md) — A layout container that aligns overlapping content in 3D space.
