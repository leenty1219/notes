---
title: "scaleBy(x:y:)"
path: /documentation/swiftui/graphicscontext/scaleby(x:y:)
url: https://developer.apple.com/documentation/swiftui/graphicscontext/scaleby(x:y:)
kind: method
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# scaleBy(x:y:)

*Instance Method*

Scales subsequent drawing operations by an amount in each dimension.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
mutating func scaleBy(x: CGFloat, y: CGFloat)
```

## Parameters

- `x`: The amount to scale in the horizontal direction.
- `y`: The amount to scale in the vertical direction.

## Discussion

Calling this method is equivalent to updating the context’s [`transform`](transform.md) directly using the given scale factors:

```swift
transform = transform.scaledBy(x: x, y: y)
```

## See Also

### Applying transforms

- [`rotate(by:)`](rotate(by_)~f161d3.md) — Rotates subsequent drawing operations by an angle.
- [`translateBy(x:y:)`](translateby(x_y_)~fc6865.md) — Moves subsequent drawing operations by an amount in each dimension.
- [`concatenate(_:)`](concatenate(__)~f31644.md) — Appends the given transform to the context’s existing transform.
- [`transform`](transform.md) — The current transform matrix, defining user space coordinates.
