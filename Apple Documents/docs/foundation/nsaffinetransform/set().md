---
title: "set()"
path: /documentation/foundation/nsaffinetransform/set()
url: https://developer.apple.com/documentation/foundation/nsaffinetransform/set()
kind: method
module: Foundation
platforms: "macOS 10.0+"
---

# set()

*Instance Method*

Sets the current transformation matrix to the receiver’s transformation matrix.

**Availability:** macOS 10.0+

```swift
func set()
```

## Discussion

The current transformation is stored in the current graphics context and is applied to subsequent drawing operations. You should use this method sparingly because it removes the existing transformation matrix, which is an accumulation of transformation matrices for the screen, window, and any superviews. Instead use the [`concat()`](concat().md) method to add this transformation matrix to the current transformation matrix.

## See Also

### Setting and Building the Current Transformation Matrix

- [`concat()`](concat().md) — Appends the receiver’s matrix to the current transformation matrix stored in the current graphics context, replacing the current transformation matrix with the result.
