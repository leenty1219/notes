---
title: "CGGeometry"
path: /documentation/coregraphics/cggeometry
url: https://developer.apple.com/documentation/coregraphics/cggeometry
kind: collectionGroup
module: Core Graphics
---

# CGGeometry

*API Collection*

Various structures and associated functions for 2D geometric primitives.

## Overview

The data structure [`CGPoint`](../corefoundation/cgpoint.md) represents a point in a two-dimensional coordinate system. The data structure [`CGRect`](../corefoundation/cgrect.md) represents the location and dimensions of a rectangle. The data structure [`CGSize`](../corefoundation/cgsize.md) represents the dimensions of width and height.

A [`CGPoint`](../corefoundation/cgpoint.md), [`CGRect`](../corefoundation/cgrect.md), or [`CGSize`](../corefoundation/cgsize.md) structure does not explicitly define the unit of measure for its member quantities. A point’s x- and y-coordinates or a size’s width and height are unitless quantities—whether such measurements are treated as pixels, scale-factor-independent points, texture elements (texels), or some other unit depends on the API using the measurement, and on the context in which that API is used. For example, a [`CGRect`](../corefoundation/cgrect.md) structure specifying the frame of an [`NSView`](../appkit/nsview.md) or [`UIView`](../uikit/uiview.md) object defines the view’s dimensions in points, not pixels. However, the effects of using a [`CGPoint`](../corefoundation/cgpoint.md) structure in a [`CGContext`](cgcontext.md) drawing operation depend on the scale factor associated with that context. Where not otherwise specified, you can assume that a [`CGPoint`](../corefoundation/cgpoint.md), [`CGRect`](../corefoundation/cgrect.md), or [`CGSize`](../corefoundation/cgsize.md) structure is defined in points, not pixels. (For details, see [Drawing and Printing Guide for iOS](https://developer.apple.com/library/archive/documentation/2DDrawing/Conceptual/DrawingPrintingiOS/Introduction/Introduction.html#//apple_ref/doc/uid/TP40010156) or [High Resolution Guidelines for OS X](https://developer.apple.com/library/archive/documentation/GraphicsAnimation/Conceptual/HighResolutionOSX/Introduction/Introduction.html#//apple_ref/doc/uid/TP40012302).)

The height and width stored in a [`CGRect`](../corefoundation/cgrect.md) data structure can be negative. For example, a rectangle with an origin of `[0.0, 0.0]` and a size of `[10.0,10.0]`  is exactly equivalent to a rectangle with an origin of `[10.0, 10.0]` and a size of `[-10.0,-10.0]`. Your application can standardize a rectangle—that is, ensure that the height and width are stored as positive values—by calling the `CGRectStandardize` function. All functions described in this reference that take [`CGRect`](../corefoundation/cgrect.md) data structures as inputs implicitly standardize those rectangles before calculating their results. For this reason, your applications should avoid directly reading and writing the data stored in the [`CGRect`](../corefoundation/cgrect.md) data structure. Instead, use the functions described here to manipulate rectangles and to retrieve their characteristics.

## Topics

### Creating a Dictionary Representation from a Geometric Primitive

- [`CGPointCreateDictionaryRepresentation(_:)`](cgpointcreatedictionaryrepresentation(__)~121328.md) — Returns a dictionary representation of the specified point.
- [`CGSizeCreateDictionaryRepresentation(_:)`](cgsizecreatedictionaryrepresentation(__)~b24b99.md) — Returns a dictionary representation of the specified size.
- [`CGRectCreateDictionaryRepresentation(_:)`](cgrectcreatedictionaryrepresentation(__)~4353df.md) — Returns a dictionary representation of the provided rectangle.

### Creating a Geometric Primitive from a Dictionary Representation

- [`CGPointMakeWithDictionaryRepresentation(_:_:)`](cgpointmakewithdictionaryrepresentation(____)~b36d25.md) — Fills in a point using the contents of the specified dictionary.
- [`CGSizeMakeWithDictionaryRepresentation(_:_:)`](cgsizemakewithdictionaryrepresentation(____)~ac3460.md) — Fills in a size using the contents of the specified dictionary.
- [`CGRectMakeWithDictionaryRepresentation(_:_:)`](cgrectmakewithdictionaryrepresentation(____)~8a7752.md) — Fills in a rectangle using the contents of the specified dictionary.

### Creating a Geometric Primitive from Values

- [`CGPointMake(_:_:)`](cgpointmake(____)~362f9b.md) — Returns a point with the specified coordinates.
- [`CGRectMake(_:_:_:_:)`](cgrectmake(________)~403882.md) — Returns a rectangle with the specified coordinate and size values.
- [`CGSizeMake(_:_:)`](cgsizemake(____)~50fd19.md) — Returns a size with the specified dimension values.
- [`CGVectorMake(_:_:)`](cgvectormake(____)~d71a69.md) — Returns a vector with the specified dimension values.

### Modifying Rectangles

- [`CGRectInset(_:_:_:)`](cgrectinset(______)~3d8da5.md) — Returns a rectangle that is smaller or larger than the source rectangle, with the same center point.
- [`CGRectIntegral(_:)`](cgrectintegral(__)~72a8d8.md) — Returns the smallest rectangle that results from converting the source rectangle values to integers.
- [`CGRectIntersection(_:_:)`](cgrectintersection(____)~5a8eb6.md) — Returns the intersection of two rectangles.
- [`CGRectOffset(_:_:_:)`](cgrectoffset(______)~16d963.md) — Returns a rectangle with an origin that is offset from that of the source rectangle.
- [`CGRectStandardize(_:)`](cgrectstandardize(__)~334c14.md) — Returns a rectangle with a positive width and height.
- [`CGRectUnion(_:_:)`](cgrectunion(____)~dfe7cc.md) — Returns the smallest rectangle that contains the two source rectangles.

### Comparing Values

- [`CGRectEqualToRect(_:_:)`](cgrectequaltorect(____)~dea8f5.md) — Returns whether two rectangles are equal in size and position. *(deprecated)*
- [`CGRectIntersectsRect(_:_:)`](cgrectintersectsrect(____)~6c1d09.md) — Returns whether two rectangles intersect.

### Checking for Membership

- [`CGRectContainsPoint(_:_:)`](cgrectcontainspoint(____)~59032c.md) — Returns whether a rectangle contains a specified point.
- [`CGRectContainsRect(_:_:)`](cgrectcontainsrect(____)~716bab.md) — Returns whether the first rectangle contains the second rectangle.

### Getting Min, Mid, and Max Values

- [`CGRectGetMinX(_:)`](cgrectgetminx(__)~fdcc04.md) — Returns the smallest value for the x-coordinate of the rectangle.
- [`CGRectGetMinY(_:)`](cgrectgetminy(__)~eb46d9.md) — Returns the smallest value for the y-coordinate of the rectangle.
- [`CGRectGetMidX(_:)`](cgrectgetmidx(__)~521aa1.md) — Returns the x- coordinate that establishes the center of a rectangle.
- [`CGRectGetMidY(_:)`](cgrectgetmidy(__)~7e1229.md) — Returns the y-coordinate that establishes the center of the rectangle.
- [`CGRectGetMaxX(_:)`](cgrectgetmaxx(__)~cfb869.md) — Returns the largest value of the x-coordinate for the rectangle.
- [`CGRectGetMaxY(_:)`](cgrectgetmaxy(__)~c94329.md) — Returns the largest value for the y-coordinate of the rectangle.

### Getting Height and Width

- [`CGRectGetHeight(_:)`](cgrectgetheight(__)~4589d7.md) — Returns the height of a rectangle.
- [`CGRectGetWidth(_:)`](cgrectgetwidth(__)~bbcafc.md) — Returns the width of a rectangle.

### Checking Rectangle Characteristics

- [`CGRectIsEmpty(_:)`](cgrectisempty(__)~1753a4.md) — Returns whether a rectangle has zero width or height, or is a null rectangle.
- [`CGRectIsNull(_:)`](cgrectisnull(__)~928c8e.md) — Returns whether the rectangle is equal to the null rectangle.
- [`CGRectIsInfinite(_:)`](cgrectisinfinite(__)~77c49d.md) — Returns whether a rectangle is infinite.

### Data Types

- [`CGFloat`](../corefoundation/cgfloat-swift.struct.md) — The basic type for floating-point scalar values in Core Graphics and related frameworks.
- [`CGPoint`](../corefoundation/cgpoint.md)
- [`CGRect`](../corefoundation/cgrect.md)
- [`CGSize`](../corefoundation/cgsize.md) — A structure that contains width and height values.
- [`CGVector`](../corefoundation/cgvector.md) — A structure that contains a two-dimensional vector.

### Constants

- [`CGRectInfinite`](cgrectinfinite.md) — A rectangle that has infinite extent.
- [Geometric Zeros](geometric-zeros.md) — A zero point, zero rectangle, or zero size.
- [`CGRectNull`](cgrectnull.md) — The null rectangle, representing an invalid value.
- [`CGRectEdge`](../corefoundation/cgrectedge.md)
- [CGFloat Informational Macros](cgfloat-informational-macros.md) — Informational macros for the `CGFloat` type.

## See Also

### Related Documentation

- [Quartz 2D Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/drawingwithquartz2d/Introduction/Introduction.html#//apple_ref/doc/uid/TP30001066)
