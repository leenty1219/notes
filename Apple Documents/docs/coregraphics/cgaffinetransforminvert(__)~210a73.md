---
title: "CGAffineTransformInvert(_:)"
path: /documentation/coregraphics/cgaffinetransforminvert(_:)
url: https://developer.apple.com/documentation/coregraphics/cgaffinetransforminvert(_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGAffineTransformInvert(_:)

*Function*

Returns an affine transformation matrix constructed by inverting an existing affine transform.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGAffineTransformInvert(_ t: CGAffineTransform) -> CGAffineTransform
```

## Parameters

- `t`: An existing affine transform.

## Return Value

A new affine transformation matrix. If the affine transform passed in parameter `t` cannot be inverted, the affine transform is returned unchanged.

## Discussion

Inversion is generally used to provide reverse transformation of points within transformed objects. Given the coordinates (x,y), which have been transformed by a given matrix to new coordinates (x’,y’), transforming the coordinates (x’,y’) by the inverse matrix produces the original coordinates (x,y).

## See Also

### Modifying Affine Transformations

- [`CGAffineTransformTranslate(_:_:_:)`](cgaffinetransformtranslate(______)~dbecf2.md) — Returns an affine transformation matrix constructed by translating an existing affine transform.
- [`CGAffineTransformScale(_:_:_:)`](cgaffinetransformscale(______)~660a1d.md) — Returns an affine transformation matrix constructed by scaling an existing affine transform.
- [`CGAffineTransformRotate(_:_:)`](cgaffinetransformrotate(____)~24b116.md) — Returns an affine transformation matrix constructed by rotating an existing affine transform.
- [`CGAffineTransformConcat(_:_:)`](cgaffinetransformconcat(____)~6e72b9.md) — Returns an affine transformation matrix constructed by combining two existing affine transforms.
