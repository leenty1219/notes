---
title: "CATransform3DConcat(_:_:)"
path: /documentation/quartzcore/catransform3dconcat(_:_:)
url: https://developer.apple.com/documentation/quartzcore/catransform3dconcat(_:_:)
kind: func
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# CATransform3DConcat(_:_:)

*Function*

Concatenates `b` to `a` and returns the result: `t = a * b`.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
func CATransform3DConcat(_ a: CATransform3D, _ b: CATransform3D) -> CATransform3D
```

## See Also

### Chaining Transforms

- [`CATransform3DTranslate(_:_:_:_:)`](catransform3dtranslate(________)~08bc8b.md) — Translates `t` by `(tx, ty, tz)` and returns the result: `t` `= translate(tx, ty, tz) * t`.
- [`CATransform3DScale(_:_:_:_:)`](catransform3dscale(________)~0f6f0a.md) — Scales `t` by `(sx, sy, sz)` and returns the result: `t = scale(sx, sy, sz) * t`.
- [`CATransform3DRotate(_:_:_:_:_:)`](catransform3drotate(__________)~f3bcb0.md) — Rotates `t` by `angle` radians about the vector `(x, y, z)` and returns the result.
