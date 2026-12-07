---
title: "concentricCornerRadii"
path: /documentation/swiftui/geometryproxy/concentriccornerradii
url: https://developer.apple.com/documentation/swiftui/geometryproxy/concentriccornerradii
kind: property
module: SwiftUI
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# concentricCornerRadii

*Instance Property*

The concentric corner radii for this view’s bounds relative to the container shape.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
var concentricCornerRadii: RectangleCornerRadii? { get }
```

## Return Value

The resolved corner radii, or `nil` if no container shape is set or the shape does not provide sufficient corner info.

## Discussion

Concentric corners share the same center point as the container’s corners, creating visually harmonious nested rounded rectangles. The radius for each corner is calculated as the container’s corner radius minus the distance from this view’s corner to the container’s corner.

Unlike [`ConcentricRectangle`](../concentricrectangle.md), which calculates and draws the shape, this property only returns the calculated radii. This allows you to use the values for custom drawing, animations, or other purposes:

```swift
GeometryReader { geometry in
    Canvas { context, size in
        if let radii = geometry.concentricCornerRadii {
            let path = Path(
                roundedRect: CGRect(origin: .zero, size: size),
                cornerRadii: radii
            )
            context.fill(path, with: .color(.blue))
        }
    }
}
.containerShape(.rect(cornerRadius: 48))
```

Each corner’s radius depends on its position relative to the container:

- Corners aligned with the container’s corners get concentric radii
- Corners far from the container’s corners get zero radii
- The radius is clamped to the view’s maximum possible radius

> **See Also**
>
> [`ConcentricRectangle`](../concentricrectangle.md)

## See Also

### Accessing geometry characteristics

- [`bounds(of:)`](bounds(of_)~e2d131.md) — Returns the given coordinate space’s bounds rectangle, converted to the local coordinate space.
- [`concentricCornerRadii(in:)`](concentriccornerradii(in_)~3bba09.md) — Returns the concentric corner radii for the specified frame relative to the container shape.
- [`containerCornerInsets`](containercornerinsets.md) — Returns the corner insets of the container view. Use this value to adjust the geometry of a view based on the overlapping corner insets of the container view. Corner insets may include pieces of system UI as well as the corner radii for ...
- [`size`](size.md) — The size of the container view.
- [`safeAreaInsets`](safeareainsets.md) — The safe area inset of the container view.
- [`subscript(_:)`](subscript(__)~a99b68.md) — Resolves the value of an anchor to the container view.
- [`transform(in:)`](transform(in_)~c2ca00.md) — The container view’s 3D transform converted to a defined coordinate space.
- [`frame(in:)`](frame(in_)~fa2a69.md) — Returns the container view’s bounds rectangle, converted to a defined coordinate space.
