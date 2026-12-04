---
title: "CGAffineTransformIsIdentity(_:)"
path: /documentation/coregraphics/cgaffinetransformisidentity(_:)
url: https://developer.apple.com/documentation/coregraphics/cgaffinetransformisidentity(_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGAffineTransformIsIdentity(_:)

*Function*

Checks whether an affine transform is the identity transform.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGAffineTransformIsIdentity(_ t: CGAffineTransform) -> Bool
```

## Parameters

- `t`: The affine transform to check.

## Return Value

Returns `true` if `t` is the identity transform, `false` otherwise.

## See Also

### Evaluating Affine Transforms

- [`CGAffineTransformEqualToTransform(_:_:)`](cgaffinetransformequaltotransform(____)~81fbf5.md) — Checks whether two affine transforms are equal.
