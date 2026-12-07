---
title: "CAGradientLayer"
path: /documentation/quartzcore/cagradientlayer
url: https://developer.apple.com/documentation/quartzcore/cagradientlayer
kind: class
module: Core Animation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+"
---

# CAGradientLayer

*Class*

A layer that draws a color gradient over its background color, filling the shape of the layer.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+

```swift
class CAGradientLayer
```

## Overview

You use a gradient layer to create a color gradient containing an arbitrary number of colors. By default, the colors are spread uniformly across the layer, but you can optionally specify locations for control over the color positions through the gradient.

The following code shows how to create a gradient layer containing four colors that are evenly distributed through the gradient. Rotating the layer by 90° ([`pi`](../swift/floatingpoint/pi.md) ⁄ `2` radians) gives a horizontal gradient.

```objc
gradientLayer.colors = [UIColor.red.cgColor,
                        UIColor.yellow.cgColor,
                        UIColor.green.cgColor,
                        UIColor.blue.cgColor]
     
gradientLayer.transform = CATransform3DMakeRotation(CGFloat.pi / 2, 0, 0, 1)
```

The following figure shows the appearance of the gradient layer.

![Color gradient layer](https://developer.apple.com/images/com.apple.quartzcore/media-2825193@2x.png)

## Topics

### Gradient Style Properties

- [`colors`](cagradientlayer/colors.md) — An array of `CGColorRef` objects defining the color of each gradient stop. Animatable.
- [`locations`](cagradientlayer/locations.md) — An optional array of NSNumber objects defining the location of each gradient stop. Animatable.
- [`endPoint`](cagradientlayer/endpoint.md) — The end point of the gradient when drawn in the layer’s coordinate space. Animatable.
- [`startPoint`](cagradientlayer/startpoint.md) — The start point of the gradient when drawn in the layer’s coordinate space. Animatable.
- [`type`](cagradientlayer/type.md) — Style of gradient drawn by the layer.

### Constants

- [Gradient Types](gradient-types.md) — The style of gradient drawn by the layer.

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
- [`CAShapeLayer`](cashapelayer.md) — A layer that draws a cubic Bezier spline in its coordinate space.
