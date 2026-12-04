---
title: "CATransform3DRotate(_:_:_:_:_:)"
path: /documentation/quartzcore/catransform3drotate(_:_:_:_:_:)
url: https://developer.apple.com/documentation/quartzcore/catransform3drotate(_:_:_:_:_:)
kind: func
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# CATransform3DRotate(_:_:_:_:_:)

*Function*

Rotates `t` by `angle` radians about the vector `(x, y, z)` and returns the result.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
func CATransform3DRotate(_ t: CATransform3D, _ angle: CGFloat, _ x: CGFloat, _ y: CGFloat, _ z: CGFloat) -> CATransform3D
```

## Discussion

If the vector has zero length, the behavior is undefined: `t` = `rotation(angle, x, y, z) * t`.

## See Also

### Chaining Transforms

- [`CATransform3DConcat(_:_:)`](catransform3dconcat(____)~008154.md) — Concatenates `b` to `a` and returns the result: `t = a * b`.
- [`CATransform3DTranslate(_:_:_:_:)`](catransform3dtranslate(________)~08bc8b.md) — Translates `t` by `(tx, ty, tz)` and returns the result: `t` `= translate(tx, ty, tz) * t`.
- [`CATransform3DScale(_:_:_:_:)`](catransform3dscale(________)~0f6f0a.md) — Scales `t` by `(sx, sy, sz)` and returns the result: `t = scale(sx, sy, sz) * t`.
