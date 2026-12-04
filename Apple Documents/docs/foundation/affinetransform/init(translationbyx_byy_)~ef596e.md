---
title: "init(translationByX:byY:)"
path: /documentation/foundation/affinetransform/init(translationbyx:byy:)
url: https://developer.apple.com/documentation/foundation/affinetransform/init(translationbyx:byy:)
kind: init
module: Foundation
platforms: "macOS 10.10+"
---

# init(translationByX:byY:)

*Initializer*

Creates an affine transformation matrix from translation values.

**Availability:** macOS 10.10+

```swift
init(translationByX x: CGFloat, byY y: CGFloat)
```

## Parameters

- `x`: The horizontal translation value.
- `y`: The vertical translation value.

## Discussion

The matrix takes the following form:

```swift
[ 1  0  0 ]
[ 0  1  0 ]
[ x  y  1 ]
```

## See Also

### Creating Transforms

- [`init()`](init().md) — Creates an affine transformation matrix with identity values.
- [`init(rotationByDegrees:)`](init(rotationbydegrees_)~3b5a61.md) — Creates an affine transformation matrix from a rotation angle.
- [`init(rotationByRadians:)`](init(rotationbyradians_)~144ef8.md) — Creates an affine transformation matrix from a rotation angle.
- [`init(scale:)`](init(scale_)~3a9814.md) — Creates an affine transformation matrix from scaling a single value.
- [`init(scaleByX:byY:)`](init(scalebyx_byy_)~4c3ede.md) — Creates an affine transformation matrix from scaling values.
- [`init(m11:m12:m21:m22:tX:tY:)`](init(m11_m12_m21_m22_tx_ty_)~42d765.md) — Creates an affine transformation.
