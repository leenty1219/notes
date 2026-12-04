---
title: "CAShapeLayer"
path: /documentation/quartzcore/cashapelayer
url: https://developer.apple.com/documentation/quartzcore/cashapelayer
kind: class
module: Core Animation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+"
---

# CAShapeLayer

*Class*

A layer that draws a cubic Bezier spline in its coordinate space.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+

```swift
class CAShapeLayer
```

## Overview

The shape is composited between the layer’s contents and its first sublayer.

The shape will be drawn antialiased, and whenever possible it will be mapped into screen space before being rasterized to preserve resolution independence. However, certain kinds of image processing operations, such as CoreImage filters, applied to the layer or its ancestors may force rasterization in a local coordinate space.

The following code shows how you can build complex, composite paths and display them using a shape layer. In this example, a series of progressively transformed ellipses form a simple flower shape. The shape layer that displays the path has its [`fillRule`](cashapelayer/fillrule.md) set to [`evenOdd`](cashapelayerfillrule/evenodd.md) which stops the overlapping “petals” from filling with the yellow [`fillColor`](cashapelayer/fillcolor.md).

```swift
let width: CGFloat = 640
let height: CGFloat = 640
     
let shapeLayer = CAShapeLayer()
shapeLayer.frame = CGRect(x: 0, y: 0,
                          width: width, height: height)
     
let path = CGMutablePath()
     
stride(from: 0, to: CGFloat.pi * 2, by: CGFloat.pi / 6).forEach {
    angle in 
    var transform  = CGAffineTransform(rotationAngle: angle)
        .concatenating(CGAffineTransform(translationX: width / 2, y: height / 2))
    
    let petal = CGPath(ellipseIn: CGRect(x: -20, y: 0, width: 40, height: 100),
                       transform: &transform)
    
    path.addPath(petal)
}
    
shapeLayer.path = path
shapeLayer.strokeColor = UIColor.red.cgColor
shapeLayer.fillColor = UIColor.yellow.cgColor
shapeLayer.fillRule = kCAFillRuleEvenOdd
```

The following figure shows the resulting shape layer.

![Composite path displayed in a shape layer](https://developer.apple.com/images/com.apple.quartzcore/media-2825196@2x.png)

> **Note**
>
>  Shape rasterization may favor speed over accuracy. For example, pixels with multiple intersecting path segments may not give exact results.

## Topics

### Specifying the Shape Path

- [`path`](cashapelayer/path.md) — The path defining the shape to be rendered. Animatable.

### Accessing Shape Style Properties

- [`fillColor`](cashapelayer/fillcolor.md) — The color used to fill the shape’s path. Animatable.
- [`fillRule`](cashapelayer/fillrule.md) — The fill rule used when filling the shape’s path.
- [`lineCap`](cashapelayer/linecap.md) — Specifies the line cap style for the shape’s path.
- [`lineDashPattern`](cashapelayer/linedashpattern.md) — The dash pattern applied to the shape’s path when stroked.
- [`lineDashPhase`](cashapelayer/linedashphase.md) — The dash phase applied to the shape’s path when stroked. Animatable.
- [`lineJoin`](cashapelayer/linejoin.md) — Specifies the line join style for the shape’s path.
- [`lineWidth`](cashapelayer/linewidth.md) — Specifies the line width of the shape’s path. Animatable.
- [`miterLimit`](cashapelayer/miterlimit.md) — The miter limit used when stroking the shape’s path. Animatable.
- [`strokeColor`](cashapelayer/strokecolor.md) — The color used to stroke the shape’s path. Animatable.
- [`strokeStart`](cashapelayer/strokestart.md) — The relative location at which to begin stroking the path. Animatable.
- [`strokeEnd`](cashapelayer/strokeend.md) — The relative location at which to stop stroking the path. Animatable.

### Constants

- [Shape Fill Mode Values](shape-fill-mode-values.md) — These constants specify the possible fill modes for [`fillRule`](cashapelayer/fillrule.md).
- [Line Join Values](line-join-values.md) — These constants specify the shape of the joints between connected segments of a stroked path.
- [Line Cap Values](line-cap-values.md) — These constants specify the shape of endpoints for an open path when stroked.

## Relationships

### Inherits From

- [`CALayer`](calayer.md) — An object that manages image-based content and allows you to perform animations on that content.

### Conforms To

- [`CAMediaTiming`](camediatiming.md) — Methods that model a hierarchical timing system, allowing objects to map time between their parent and local time.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Text, Shapes, and Gradients

- [`CATextLayer`](catextlayer.md) — A layer that provides simple text layout and rendering of plain or attributed strings.
- [`CAGradientLayer`](cagradientlayer.md) — A layer that draws a color gradient over its background color, filling the shape of the layer.
