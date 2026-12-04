---
title: "bounds(of:)"
path: /documentation/swiftui/geometryproxy/bounds(of:)
url: https://developer.apple.com/documentation/swiftui/geometryproxy/bounds(of:)
kind: method
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# bounds(of:)

*Instance Method*

Returns the given coordinate space’s bounds rectangle, converted to the local coordinate space.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
func bounds(of coordinateSpace: NamedCoordinateSpace) -> CGRect?
```

## See Also

### Accessing geometry characteristics

- [`concentricCornerRadii`](concentriccornerradii.md) — The concentric corner radii for this view’s bounds relative to the container shape.
- [`concentricCornerRadii(in:)`](concentriccornerradii(in_)~3bba09.md) — Returns the concentric corner radii for the specified frame relative to the container shape.
- [`containerCornerInsets`](containercornerinsets.md) — Returns the corner insets of the container view. Use this value to adjust the geometry of a view based on the overlapping corner insets of the container view. Corner insets may include pieces of system UI as well as the corner radii for ...
- [`size`](size.md) — The size of the container view.
- [`safeAreaInsets`](safeareainsets.md) — The safe area inset of the container view.
- [`subscript(_:)`](subscript(__)~a99b68.md) — Resolves the value of an anchor to the container view.
- [`transform(in:)`](transform(in_)~c2ca00.md) — The container view’s 3D transform converted to a defined coordinate space.
- [`frame(in:)`](frame(in_)~fa2a69.md) — Returns the container view’s bounds rectangle, converted to a defined coordinate space.
