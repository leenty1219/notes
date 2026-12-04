---
title: "transform(in:)"
path: /documentation/swiftui/geometryproxy/transform(in:)
url: https://developer.apple.com/documentation/swiftui/geometryproxy/transform(in:)
kind: method
module: SwiftUI
platforms: "visionOS 1.0+"
---

# transform(in:)

*Instance Method*

The container view’s 3D transform converted to a defined coordinate space.

**Availability:** visionOS 1.0+

```swift
func transform(in coordinateSpace: some CoordinateSpaceProtocol) -> AffineTransform3D?
```

## Discussion

If the view doesn’t have a well defined transform, such as if it is affected by a projection transform, this function may return `nil`.

## See Also

### Accessing geometry characteristics

- [`bounds(of:)`](bounds(of_)~e2d131.md) — Returns the given coordinate space’s bounds rectangle, converted to the local coordinate space.
- [`concentricCornerRadii`](concentriccornerradii.md) — The concentric corner radii for this view’s bounds relative to the container shape.
- [`concentricCornerRadii(in:)`](concentriccornerradii(in_)~3bba09.md) — Returns the concentric corner radii for the specified frame relative to the container shape.
- [`containerCornerInsets`](containercornerinsets.md) — Returns the corner insets of the container view. Use this value to adjust the geometry of a view based on the overlapping corner insets of the container view. Corner insets may include pieces of system UI as well as the corner radii for ...
- [`size`](size.md) — The size of the container view.
- [`safeAreaInsets`](safeareainsets.md) — The safe area inset of the container view.
- [`subscript(_:)`](subscript(__)~a99b68.md) — Resolves the value of an anchor to the container view.
- [`frame(in:)`](frame(in_)~fa2a69.md) — Returns the container view’s bounds rectangle, converted to a defined coordinate space.
