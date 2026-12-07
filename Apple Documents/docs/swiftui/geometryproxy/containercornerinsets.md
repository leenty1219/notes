---
title: "containerCornerInsets"
path: /documentation/swiftui/geometryproxy/containercornerinsets
url: https://developer.apple.com/documentation/swiftui/geometryproxy/containercornerinsets
kind: property
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# containerCornerInsets

*Instance Property*

Returns the corner insets of the container view. Use this value to adjust the geometry of a view based on the overlapping corner insets of the container view. Corner insets may include pieces of system UI as well as the corner radii for windows and presentations.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var containerCornerInsets: RectangleCornerInsets { get }
```

## Discussion

```swift
GeometryReader { geometry in
    NavigationTitleView()
        .offset(x: geometry.containerCornerInsets.topLeading.width)
}
```

Container corner inset sizes may not be uniform. For example, on iPadOS and macOS, when the window fills the entire screen without displaying window controls, the inset sizes will always be zero. When that window does display window controls, and the view overlaps the window control area, the corner inset size for the top leading corner will be the size of the overlapping area.

## See Also

### Accessing geometry characteristics

- [`bounds(of:)`](bounds(of_)~e2d131.md) — Returns the given coordinate space’s bounds rectangle, converted to the local coordinate space.
- [`concentricCornerRadii`](concentriccornerradii.md) — The concentric corner radii for this view’s bounds relative to the container shape.
- [`concentricCornerRadii(in:)`](concentriccornerradii(in_)~3bba09.md) — Returns the concentric corner radii for the specified frame relative to the container shape.
- [`size`](size.md) — The size of the container view.
- [`safeAreaInsets`](safeareainsets.md) — The safe area inset of the container view.
- [`subscript(_:)`](subscript(__)~a99b68.md) — Resolves the value of an anchor to the container view.
- [`transform(in:)`](transform(in_)~c2ca00.md) — The container view’s 3D transform converted to a defined coordinate space.
- [`frame(in:)`](frame(in_)~fa2a69.md) — Returns the container view’s bounds rectangle, converted to a defined coordinate space.
