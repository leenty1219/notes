---
title: "CGAffineTransformEqualToTransform(_:_:)"
path: /documentation/coregraphics/cgaffinetransformequaltotransform(_:_:)
url: https://developer.apple.com/documentation/coregraphics/cgaffinetransformequaltotransform(_:_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGAffineTransformEqualToTransform(_:_:)

*Function*

Checks whether two affine transforms are equal.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGAffineTransformEqualToTransform(_ t1: CGAffineTransform, _ t2: CGAffineTransform) -> Bool
```

## Parameters

- `t1`: An affine transform.
- `t2`: An affine transform.

## Return Value

Returns `true` if `t1` and `t2` are equal, `false` otherwise.

## See Also

### Evaluating Affine Transforms

- [`CGAffineTransformIsIdentity(_:)`](cgaffinetransformisidentity(__)~26f8b5.md) — Checks whether an affine transform is the identity transform.
