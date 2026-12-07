---
title: "CGAffineTransformMakeTranslation(_:_:)"
path: /documentation/coregraphics/cgaffinetransformmaketranslation(_:_:)
url: https://developer.apple.com/documentation/coregraphics/cgaffinetransformmaketranslation(_:_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGAffineTransformMakeTranslation(_:_:)

*Function*

Returns an affine transformation matrix constructed from translation values you provide.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGAffineTransformMakeTranslation(_ tx: CGFloat, _ ty: CGFloat) -> CGAffineTransform
```

## Parameters

- `tx`: The value by which to move the x-axis of the coordinate system.
- `ty`: The value by which to move the y-axis of the coordinate system.

## Return Value

A new affine transform matrix.

## Discussion

This function creates a `CGAffineTransform` structure. which you can use (and reuse, if you want) to move a coordinate system. The matrix takes the following form:

![A 3 by 3 matrix for translation.](https://developer.apple.com/images/com.apple.coregraphics/media-1966750@2x.png)

Because the third column is always `(0,0,1)`, the `CGAffineTransform` data structure returned by this function contains values for only the first two columns.

These are the resulting equations used to apply the translation to a point (x,y):

![Translation equations.](https://developer.apple.com/images/com.apple.coregraphics/media-1966756@2x.png)

If you want only to move the location where an object is drawn, it is not necessary to construct an affine transform to do so. The most direct way to move your drawing is by calling the function [`translateBy(x:y:)`](cgcontext/translateby(x_y_)~fc6865.md).

## See Also

### Creating an Affine Transformation Matrix

- [`CGAffineTransformMake(_:_:_:_:_:_:)`](cgaffinetransformmake(____________)~6c2221.md) — Returns an affine transformation matrix constructed from values you provide.
- [`CGAffineTransformMakeRotation(_:)`](cgaffinetransformmakerotation(__)~5de13a.md) — Returns an affine transformation matrix constructed from a rotation value you provide.
- [`CGAffineTransformMakeScale(_:_:)`](cgaffinetransformmakescale(____)~d7e134.md) — Returns an affine transformation matrix constructed from scaling values you provide.
