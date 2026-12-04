---
title: "CATransform3DGetAffineTransform(_:)"
path: /documentation/quartzcore/catransform3dgetaffinetransform(_:)
url: https://developer.apple.com/documentation/quartzcore/catransform3dgetaffinetransform(_:)
kind: func
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# CATransform3DGetAffineTransform(_:)

*Function*

Returns the affine transform represented by `t`.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
func CATransform3DGetAffineTransform(_ t: CATransform3D) -> CGAffineTransform
```

## Discussion

If `t` can not be exactly represented as an affine transform, the return value is undefined.

## See Also

### Converting to and from Core Graphics Affine Transforms

- [`CATransform3DMakeAffineTransform(_:)`](catransform3dmakeaffinetransform(__)~b19d48.md) — Returns a transform with the same effect as affine transform `m`.
