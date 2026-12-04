---
title: "CATransform3DMakeRotation(_:_:_:_:)"
path: /documentation/quartzcore/catransform3dmakerotation(_:_:_:_:)
url: https://developer.apple.com/documentation/quartzcore/catransform3dmakerotation(_:_:_:_:)
kind: func
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# CATransform3DMakeRotation(_:_:_:_:)

*Function*

Returns a transform that rotates by `angle` radians about the vector `(x, y, z)`.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
func CATransform3DMakeRotation(_ angle: CGFloat, _ x: CGFloat, _ y: CGFloat, _ z: CGFloat) -> CATransform3D
```

## Discussion

If the vector has length zero, this function returns the identity transform.

## See Also

### Creating Transforms

- [`CATransform3DMakeTranslation(_:_:_:)`](catransform3dmaketranslation(______)~72e7e8.md) — Returns a transform that translates by `(tx, ty, tz)`.
- [`CATransform3DMakeScale(_:_:_:)`](catransform3dmakescale(______)~4d327d.md) — Returns a transform that scales by `(sx, sy, sz)`.
