---
title: "CGAffineTransformRotate(_:_:)"
path: /documentation/coregraphics/cgaffinetransformrotate(_:_:)
url: https://developer.apple.com/documentation/coregraphics/cgaffinetransformrotate(_:_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGAffineTransformRotate(_:_:)

*Function*

Returns an affine transformation matrix constructed by rotating an existing affine transform.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGAffineTransformRotate(_ t: CGAffineTransform, _ angle: CGFloat) -> CGAffineTransform
```

## Parameters

- `t`: An existing affine transform.
- `angle`: The angle, in radians, by which to rotate the affine transform. In iOS, a positive value specifies counterclockwise rotation and a negative value specifies clockwise rotation. In macOS, a positive value specifies clockwise rotation and a negative value specifies counterclockwise rotation.

## Return Value

A new affine transformation matrix.

## Discussion

You use this function to create a new affine transformation matrix by adding a rotation value to an existing affine transform. The resulting structure represents a new affine transform, which you can use (and reuse, if you want) to rotate a coordinate system.

The actual direction of rotation is dependent on the coordinate system orientation of the target platform, which is different in iOS and macOS.

## See Also

### Modifying Affine Transformations

- [`CGAffineTransformTranslate(_:_:_:)`](cgaffinetransformtranslate(______)~dbecf2.md) — Returns an affine transformation matrix constructed by translating an existing affine transform.
- [`CGAffineTransformScale(_:_:_:)`](cgaffinetransformscale(______)~660a1d.md) — Returns an affine transformation matrix constructed by scaling an existing affine transform.
- [`CGAffineTransformInvert(_:)`](cgaffinetransforminvert(__)~210a73.md) — Returns an affine transformation matrix constructed by inverting an existing affine transform.
- [`CGAffineTransformConcat(_:_:)`](cgaffinetransformconcat(____)~6e72b9.md) — Returns an affine transformation matrix constructed by combining two existing affine transforms.
