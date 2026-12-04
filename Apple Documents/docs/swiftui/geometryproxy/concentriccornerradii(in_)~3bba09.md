---
title: "concentricCornerRadii(in:)"
path: /documentation/swiftui/geometryproxy/concentriccornerradii(in:)
url: https://developer.apple.com/documentation/swiftui/geometryproxy/concentriccornerradii(in:)
kind: method
module: SwiftUI
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# concentricCornerRadii(in:)

*Instance Method*

Returns the concentric corner radii for the specified frame relative to the container shape.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
func concentricCornerRadii(in frame: CGRect) -> RectangleCornerRadii?
```

## Parameters

- `frame`: The frame in the view’s local coordinate space for which to calculate the concentric corner radii.

## Return Value

The resolved corner radii, or `nil` if no container shape is set or the shape does not provide sufficient corner info.

## Discussion

Concentric corners share the same center point as the container’s corners. The radius for each corner is calculated as the container’s corner radius minus the distance from the frame’s corner to the container’s corner.

Unlike [`ConcentricRectangle`](../concentricrectangle.md), which calculates and draws the shape, this function only returns the calculated radii. Use this when you need corner radii for a subregion of the view, or when you want to use the values for custom drawing, animations, or other purposes:

```swift
GeometryReader { geometry in
    Canvas { context, size in
        let rect = CGRect(x: 10, y: 10, width: 80, height: 80)
        if let radii = geometry.concentricCornerRadii(in: rect) {
            let path = Path(roundedRect: rect, cornerRadii: radii)
            context.fill(path, with: .color(.blue))
        }
    }
}
.containerShape(.rect(cornerRadius: 48))
```

> **See Also**
>
> [`ConcentricRectangle`](../concentricrectangle.md)

## See Also

### Accessing geometry characteristics

- [`bounds(of:)`](bounds(of_)~e2d131.md) — Returns the given coordinate space’s bounds rectangle, converted to the local coordinate space.
- [`concentricCornerRadii`](concentriccornerradii.md) — The concentric corner radii for this view’s bounds relative to the container shape.
- [`containerCornerInsets`](containercornerinsets.md) — Returns the corner insets of the container view. Use this value to adjust the geometry of a view based on the overlapping corner insets of the container view. Corner insets may include pieces of system UI as well as the corner radii for ...
- [`size`](size.md) — The size of the container view.
- [`safeAreaInsets`](safeareainsets.md) — The safe area inset of the container view.
- [`subscript(_:)`](subscript(__)~a99b68.md) — Resolves the value of an anchor to the container view.
- [`transform(in:)`](transform(in_)~c2ca00.md) — The container view’s 3D transform converted to a defined coordinate space.
- [`frame(in:)`](frame(in_)~fa2a69.md) — Returns the container view’s bounds rectangle, converted to a defined coordinate space.
