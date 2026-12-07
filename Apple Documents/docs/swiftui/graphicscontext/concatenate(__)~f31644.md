---
title: "concatenate(_:)"
path: /documentation/swiftui/graphicscontext/concatenate(_:)
url: https://developer.apple.com/documentation/swiftui/graphicscontext/concatenate(_:)
kind: method
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# concatenate(_:)

*Instance Method*

Appends the given transform to the context’s existing transform.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
mutating func concatenate(_ matrix: CGAffineTransform)
```

## Parameters

- `matrix`: A transform to append to the existing transform.

## Discussion

Calling this method is equivalent to updating the context’s [`transform`](transform.md) directly using the `matrix` parameter:

```swift
transform = matrix.concatenating(transform)
```

## See Also

### Applying transforms

- [`scaleBy(x:y:)`](scaleby(x_y_)~8f54ab.md) — Scales subsequent drawing operations by an amount in each dimension.
- [`rotate(by:)`](rotate(by_)~f161d3.md) — Rotates subsequent drawing operations by an angle.
- [`translateBy(x:y:)`](translateby(x_y_)~fc6865.md) — Moves subsequent drawing operations by an amount in each dimension.
- [`transform`](transform.md) — The current transform matrix, defining user space coordinates.
