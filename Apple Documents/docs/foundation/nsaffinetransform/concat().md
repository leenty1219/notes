---
title: "concat()"
path: /documentation/foundation/nsaffinetransform/concat()
url: https://developer.apple.com/documentation/foundation/nsaffinetransform/concat()
kind: method
module: Foundation
platforms: "macOS 10.0+"
---

# concat()

*Instance Method*

Appends the receiver’s matrix to the current transformation matrix stored in the current graphics context, replacing the current transformation matrix with the result.

**Availability:** macOS 10.0+

```swift
func concat()
```

## Discussion

Concatenation is performed by matrix multiplication—see Manipulating Transform Values.

If this method is invoked from within an `NSView`[`draw(_:)`](../../appkit/nsview/draw(__)~adf3a2.md) method, then the current transformation matrix is an accumulation of the screen, window, and any superview’s transformation matrices. Invoking this method defines a new user coordinate system whose coordinates are mapped into the former coordinate system according to the receiver’s transformation matrix. To undo the concatenation, you must invert the receiver’s matrix and invoke this method again.

## See Also

### Related Documentation

- [`invert()`](invert().md) — Replaces the receiver’s matrix with its inverse matrix.

### Setting and Building the Current Transformation Matrix

- [`set()`](set().md) — Sets the current transformation matrix to the receiver’s transformation matrix.
