---
title: "ContentMode"
path: /documentation/swiftui/contentmode
url: https://developer.apple.com/documentation/swiftui/contentmode
kind: enum
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# ContentMode

*Enumeration*

Constants that define how a view’s content fills the available space.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@frozen enum ContentMode
```

## Mentioned in

- [Fitting images into available space](fitting-images-into-available-space.md)

## Topics

### Getting content modes

- [`ContentMode.fill`](contentmode/fill.md) — An option that resizes the content so it occupies all available space, both vertically and horizontally.
- [`ContentMode.fit`](contentmode/fit.md) — An option that resizes the content so it’s all within the available space, both vertically and horizontally.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`CaseIterable`](../swift/caseiterable.md) — A type that provides a collection of all of its values.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Scaling, rotating, or transforming a view

- [`scaledToFill()`](view/scaledtofill().md) — Scales this view to fill its parent.
- [`scaledToFit()`](view/scaledtofit().md) — Scales this view to fit its parent.
- [`scaleEffect(_:anchor:)`](view/scaleeffect(__anchor_)~529f57.md) — Scales this view uniformly by the specified factor, relative to an anchor point.
- [`scaleEffect(x:y:anchor:)`](view/scaleeffect(x_y_anchor_)~d10996.md) — Scales this view’s rendered output by the given horizontal and vertical amounts, relative to an anchor point.
- [`scaleEffect(x:y:z:anchor:)`](view/scaleeffect(x_y_z_anchor_)~7e82ea.md) — Scales this view by the specified horizontal, vertical, and depth factors, relative to an anchor point.
- [`aspectRatio(_:contentMode:)`](view/aspectratio(__contentmode_)~5b54d6.md) — Constrains this view’s dimensions to the specified aspect ratio.
- [`rotationEffect(_:anchor:)`](view/rotationeffect(__anchor_)~5bd8a2.md) — Rotates a view’s rendered output in two dimensions around the specified point.
- [`rotation3DEffect(_:axis:anchor:anchorZ:perspective:)`](view/rotation3deffect(__axis_anchor_anchorz_perspective_)~c6d150.md) — Renders a view’s content as if it’s rotated in three dimensions around the specified axis.
- [`perspectiveRotationEffect(_:axis:anchor:anchorZ:perspective:)`](view/perspectiverotationeffect(__axis_anchor_anchorz_perspective_)~c1f3e1.md) — Renders a view’s content as if it’s rotated in three dimensions around the specified axis.
- [`rotation3DEffect(_:anchor:)`](view/rotation3deffect(__anchor_)~7f1132.md) — Rotates the view’s content by the specified 3D rotation value.
- [`rotation3DEffect(_:axis:anchor:)`](view/rotation3deffect(__axis_anchor_)~7f9f85.md) — Rotates the view’s content by an angle about an axis that you specify as a tuple of elements.
- [`transformEffect(_:)`](view/transformeffect(__)~f56531.md) — Applies an affine transformation to this view’s rendered output.
- [`transform3DEffect(_:)`](view/transform3deffect(__)~bb7370.md) — Applies a 3D transformation to this view’s rendered output.
- [`projectionEffect(_:)`](view/projectioneffect(__)~032dd6.md) — Applies a projection transformation to this view’s rendered output.
- [`ProjectionTransform`](projectiontransform.md) — A 3x3 matrix that transforms points in a plane.
