---
title: "CATransform3DIsIdentity(_:)"
path: /documentation/quartzcore/catransform3disidentity(_:)
url: https://developer.apple.com/documentation/quartzcore/catransform3disidentity(_:)
kind: func
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# CATransform3DIsIdentity(_:)

*Function*

Returns a Boolean value that indicates whether the transform is the identity transform.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
func CATransform3DIsIdentity(_ t: CATransform3D) -> Bool
```

## Return Value

[`true`](../swift/true.md) if `t` is the identity transform, otherwise [`false`](../swift/false.md).

## See Also

### Determining Transform Properties

- [`CATransform3DIsAffine(_:)`](catransform3disaffine(__)~bba400.md) — Returns a Boolean value that indicates whether a transform can be exactly represented by an affine transform.
- [`CATransform3DEqualToTransform(_:_:)`](catransform3dequaltotransform(____)~3de450.md) — Returns a Boolean value that indicates whether the two transforms are exactly equal.
