---
title: "CGAffineTransformConcat(_:_:)"
path: /documentation/coregraphics/cgaffinetransformconcat(_:_:)
url: https://developer.apple.com/documentation/coregraphics/cgaffinetransformconcat(_:_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGAffineTransformConcat(_:_:)

*Function*

Returns an affine transformation matrix constructed by combining two existing affine transforms.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGAffineTransformConcat(_ t1: CGAffineTransform, _ t2: CGAffineTransform) -> CGAffineTransform
```

## Parameters

- `t1`: The first affine transform.
- `t2`: The second affine transform. This affine transform is concatenated to the first affine transform.

## Return Value

A new affine transformation matrix. That is, t’ = t1*t2.

## Discussion

Concatenation combines two affine transformation matrices by multiplying them together. You might perform several concatenations in order to create a single affine transform that contains the cumulative effects of several transformations.

Note that matrix operations are not commutative—the order in which you concatenate matrices is important. That is, the result of multiplying matrix `t1` by matrix `t2` does not necessarily equal the result of multiplying matrix `t2` by matrix `t1`.

## See Also

### Modifying Affine Transformations

- [`CGAffineTransformTranslate(_:_:_:)`](cgaffinetransformtranslate(______)~dbecf2.md) — Returns an affine transformation matrix constructed by translating an existing affine transform.
- [`CGAffineTransformScale(_:_:_:)`](cgaffinetransformscale(______)~660a1d.md) — Returns an affine transformation matrix constructed by scaling an existing affine transform.
- [`CGAffineTransformRotate(_:_:)`](cgaffinetransformrotate(____)~24b116.md) — Returns an affine transformation matrix constructed by rotating an existing affine transform.
- [`CGAffineTransformInvert(_:)`](cgaffinetransforminvert(__)~210a73.md) — Returns an affine transformation matrix constructed by inverting an existing affine transform.
