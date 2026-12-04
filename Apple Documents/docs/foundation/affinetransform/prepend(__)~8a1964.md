---
title: "prepend(_:)"
path: /documentation/foundation/affinetransform/prepend(_:)
url: https://developer.apple.com/documentation/foundation/affinetransform/prepend(_:)
kind: method
module: Foundation
platforms: "macOS 10.10+"
---

# prepend(_:)

*Instance Method*

Mutates an affine transformation by prepending another affine transform.

**Availability:** macOS 10.10+

```swift
mutating func prepend(_ transform: AffineTransform)
```

## Parameters

- `transform`: The affine transform that precedes this transform.

## See Also

### Accumulating Tranformations

- [`rotate(byDegrees:)`](rotate(bydegrees_)~66dd03.md) — Mutates an affine transformation matrix to apply a rotation.
- [`rotate(byRadians:)`](rotate(byradians_)~64a0c1.md) — Mutates an affine transformation matrix to apply a rotation.
- [`scale(_:)`](scale(__)~b359c4.md) — Mutates an affine transformation matrix to apply scaling in both x and y dimensions.
- [`scale(x:y:)`](scale(x_y_)~670d9e.md) — Mutates an affine transformation matrix to apply scaling in each of the x and y dimensions.
- [`translate(x:y:)`](translate(x_y_)~ec42e6.md) — Mutates an affine transformation matrix to perform the specified translation.
- [`append(_:)`](append(__)~1fd0af.md) — Mutates an affine transformation by appending another affine transform.
- [`invert()`](invert().md) — Inverts the transformation matrix, if possible.
- [`inverted()`](inverted().md) — Returns an inverted version of the matrix, if possible, or nil if not.
