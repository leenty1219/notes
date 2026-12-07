---
title: "transform(in:)"
path: /documentation/swiftui/geometryproxy3d/transform(in:)
url: https://developer.apple.com/documentation/swiftui/geometryproxy3d/transform(in:)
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

If the view doesn’t have a well-defined transform, such as if it’s affected by a projection transform, this function may return `nil`.

## See Also

### Accessing geometry characteristics

- [`frame(in:)`](frame(in_)~fa2a69.md) — The container view’s bounds rectangle converted to a defined coordinate space.
- [`size`](size.md) — The size of the container view.
- [`safeAreaInsets`](safeareainsets.md) — The safe area inset of the container view.
- [`subscript(_:)`](subscript(__)~a99b68.md) — Resolves the value of an anchor to the container view.
