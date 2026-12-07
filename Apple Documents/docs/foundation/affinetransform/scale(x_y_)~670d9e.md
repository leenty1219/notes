---
title: "scale(x:y:)"
path: /documentation/foundation/affinetransform/scale(x:y:)
url: https://developer.apple.com/documentation/foundation/affinetransform/scale(x:y:)
kind: method
module: Foundation
platforms: "macOS 10.10+"
---

# scale(x:y:)

*Instance Method*

Mutates an affine transformation matrix to apply scaling in each of the x and y dimensions.

**Availability:** macOS 10.10+

```swift
mutating func scale(x: CGFloat, y: CGFloat)
```

## Parameters

- `x`: The horizontal scale factor.
- `y`: The vertical scale factor.

## See Also

### Accumulating Tranformations

- [`rotate(byDegrees:)`](rotate(bydegrees_)~66dd03.md) — Mutates an affine transformation matrix to apply a rotation.
- [`rotate(byRadians:)`](rotate(byradians_)~64a0c1.md) — Mutates an affine transformation matrix to apply a rotation.
- [`scale(_:)`](scale(__)~b359c4.md) — Mutates an affine transformation matrix to apply scaling in both x and y dimensions.
- [`translate(x:y:)`](translate(x_y_)~ec42e6.md) — Mutates an affine transformation matrix to perform the specified translation.
- [`append(_:)`](append(__)~1fd0af.md) — Mutates an affine transformation by appending another affine transform.
- [`prepend(_:)`](prepend(__)~8a1964.md) — Mutates an affine transformation by prepending another affine transform.
- [`invert()`](invert().md) — Inverts the transformation matrix, if possible.
- [`inverted()`](inverted().md) — Returns an inverted version of the matrix, if possible, or nil if not.
