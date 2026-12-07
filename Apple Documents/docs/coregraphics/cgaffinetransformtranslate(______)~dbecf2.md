---
title: "CGAffineTransformTranslate(_:_:_:)"
path: /documentation/coregraphics/cgaffinetransformtranslate(_:_:_:)
url: https://developer.apple.com/documentation/coregraphics/cgaffinetransformtranslate(_:_:_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGAffineTransformTranslate(_:_:_:)

*Function*

Returns an affine transformation matrix constructed by translating an existing affine transform.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGAffineTransformTranslate(_ t: CGAffineTransform, _ tx: CGFloat, _ ty: CGFloat) -> CGAffineTransform
```

## Parameters

- `t`: An existing affine transform.
- `tx`: The value by which to move x values with the affine transform.
- `ty`: The value by which to move y values with the affine transform.

## Return Value

A new affine transformation matrix.

## Discussion

You use this function to create a new affine transform by adding translation values to an existing affine transform. The resulting structure represents a new affine transform, which you can use (and reuse, if you want) to move a coordinate system.

## See Also

### Modifying Affine Transformations

- [`CGAffineTransformScale(_:_:_:)`](cgaffinetransformscale(______)~660a1d.md) — Returns an affine transformation matrix constructed by scaling an existing affine transform.
- [`CGAffineTransformRotate(_:_:)`](cgaffinetransformrotate(____)~24b116.md) — Returns an affine transformation matrix constructed by rotating an existing affine transform.
- [`CGAffineTransformInvert(_:)`](cgaffinetransforminvert(__)~210a73.md) — Returns an affine transformation matrix constructed by inverting an existing affine transform.
- [`CGAffineTransformConcat(_:_:)`](cgaffinetransformconcat(____)~6e72b9.md) — Returns an affine transformation matrix constructed by combining two existing affine transforms.
