---
title: "rotate(by:)"
path: /documentation/swiftui/graphicscontext/rotate(by:)
url: https://developer.apple.com/documentation/swiftui/graphicscontext/rotate(by:)
kind: method
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# rotate(by:)

*Instance Method*

Rotates subsequent drawing operations by an angle.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
mutating func rotate(by angle: Angle)
```

## Parameters

- `angle`: The amount to rotate.

## Discussion

Calling this method is equivalent to updating the context’s [`transform`](transform.md) directly using the `angle` parameter:

```swift
transform = transform.rotated(by: angle.radians)
```

## See Also

### Applying transforms

- [`scaleBy(x:y:)`](scaleby(x_y_)~8f54ab.md) — Scales subsequent drawing operations by an amount in each dimension.
- [`translateBy(x:y:)`](translateby(x_y_)~fc6865.md) — Moves subsequent drawing operations by an amount in each dimension.
- [`concatenate(_:)`](concatenate(__)~f31644.md) — Appends the given transform to the context’s existing transform.
- [`transform`](transform.md) — The current transform matrix, defining user space coordinates.
