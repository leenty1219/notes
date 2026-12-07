---
title: "init(scale:)"
path: /documentation/foundation/affinetransform/init(scale:)
url: https://developer.apple.com/documentation/foundation/affinetransform/init(scale:)
kind: init
module: Foundation
platforms: "macOS 10.10+"
---

# init(scale:)

*Initializer*

Creates an affine transformation matrix from scaling a single value.

**Availability:** macOS 10.10+

```swift
init(scale factor: CGFloat)
```

## Parameters

- `factor`: The scale factor.

## Discussion

The matrix takes the following form:

```swift
[ f  0  0 ]
[ 0  f  0 ]
[ 0  0  1 ]
```

## See Also

### Creating Transforms

- [`init()`](init().md) — Creates an affine transformation matrix with identity values.
- [`init(rotationByDegrees:)`](init(rotationbydegrees_)~3b5a61.md) — Creates an affine transformation matrix from a rotation angle.
- [`init(rotationByRadians:)`](init(rotationbyradians_)~144ef8.md) — Creates an affine transformation matrix from a rotation angle.
- [`init(scaleByX:byY:)`](init(scalebyx_byy_)~4c3ede.md) — Creates an affine transformation matrix from scaling values.
- [`init(translationByX:byY:)`](init(translationbyx_byy_)~ef596e.md) — Creates an affine transformation matrix from translation values.
- [`init(m11:m12:m21:m22:tX:tY:)`](init(m11_m12_m21_m22_tx_ty_)~42d765.md) — Creates an affine transformation.
