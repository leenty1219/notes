---
title: "CGAffineTransformScale(_:_:_:)"
path: /documentation/coregraphics/cgaffinetransformscale(_:_:_:)
url: https://developer.apple.com/documentation/coregraphics/cgaffinetransformscale(_:_:_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGAffineTransformScale(_:_:_:)

*Function*

Returns an affine transformation matrix constructed by scaling an existing affine transform.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGAffineTransformScale(_ t: CGAffineTransform, _ sx: CGFloat, _ sy: CGFloat) -> CGAffineTransform
```

## Parameters

- `t`: An existing affine transform.
- `sx`: The value by which to scale x values of the affine transform.
- `sy`: The value by which to scale y values of the affine transform.

## Return Value

A new affine transformation matrix.

## Discussion

You use this function to create a new affine transformation matrix by adding scaling values to an existing affine transform. The resulting structure represents a new affine transform, which you can use (and reuse, if you want) to scale a coordinate system.

## See Also

### Modifying Affine Transformations

- [`CGAffineTransformTranslate(_:_:_:)`](cgaffinetransformtranslate(______)~dbecf2.md) — Returns an affine transformation matrix constructed by translating an existing affine transform.
- [`CGAffineTransformRotate(_:_:)`](cgaffinetransformrotate(____)~24b116.md) — Returns an affine transformation matrix constructed by rotating an existing affine transform.
- [`CGAffineTransformInvert(_:)`](cgaffinetransforminvert(__)~210a73.md) — Returns an affine transformation matrix constructed by inverting an existing affine transform.
- [`CGAffineTransformConcat(_:_:)`](cgaffinetransformconcat(____)~6e72b9.md) — Returns an affine transformation matrix constructed by combining two existing affine transforms.
