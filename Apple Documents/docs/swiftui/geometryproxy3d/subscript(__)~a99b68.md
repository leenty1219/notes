---
title: "subscript(_:)"
path: /documentation/swiftui/geometryproxy3d/subscript(_:)
url: https://developer.apple.com/documentation/swiftui/geometryproxy3d/subscript(_:)
kind: subscript
module: SwiftUI
platforms: "visionOS 1.0+"
---

# subscript(_:)

*Instance Subscript*

Resolves the value of an anchor to the container view.

**Availability:** visionOS 1.0+

```swift
subscript<T>(anchor: Anchor<T>) -> T { get }
```

## See Also

### Accessing geometry characteristics

- [`frame(in:)`](frame(in_)~fa2a69.md) — The container view’s bounds rectangle converted to a defined coordinate space.
- [`size`](size.md) — The size of the container view.
- [`safeAreaInsets`](safeareainsets.md) — The safe area inset of the container view.
- [`transform(in:)`](transform(in_)~c2ca00.md) — The container view’s 3D transform converted to a defined coordinate space.
