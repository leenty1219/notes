---
title: "CGAffineTransform"
path: /documentation/coregraphics/cgaffinetransform
url: https://developer.apple.com/documentation/coregraphics/cgaffinetransform
kind: collectionGroup
module: Core Graphics
---

# CGAffineTransform

*API Collection*

An affine transformation matrix for use in drawing 2D graphics.

## Overview

A transformation specifies how points in one coordinate system map to points in another coordinate system. An affine transformation is a special type of mapping that preserves parallel lines in a path but does not necessarily preserve lengths or angles. Scaling, rotation, and translation are the most commonly used manipulations supported by affine transforms, but skewing is also possible.

For more information on how to create, concatenate, and apply affine transformations, see [Quartz 2D Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/drawingwithquartz2d/Introduction/Introduction.html#//apple_ref/doc/uid/TP30001066).

You typically do not need to create an affine transform directly—[`CGContext`](cgcontext.md) describes functions that modify the current affine transform. If you don’t plan to reuse an affine transform, you may want to use [`scaleBy(x:y:)`](cgcontext/scaleby(x_y_)~8f54ab.md), [`rotate(by:)`](cgcontext/rotate(by_)~f161d3.md), [`translateBy(x:y:)`](cgcontext/translateby(x_y_)~fc6865.md), or [`concatenate(_:)`](cgcontext/concatenate(__)~f31644.md).

## Topics

### Creating an Affine Transformation Matrix

- [`CGAffineTransformMake(_:_:_:_:_:_:)`](cgaffinetransformmake(____________)~6c2221.md) — Returns an affine transformation matrix constructed from values you provide.
- [`CGAffineTransformMakeRotation(_:)`](cgaffinetransformmakerotation(__)~5de13a.md) — Returns an affine transformation matrix constructed from a rotation value you provide.
- [`CGAffineTransformMakeScale(_:_:)`](cgaffinetransformmakescale(____)~d7e134.md) — Returns an affine transformation matrix constructed from scaling values you provide.
- [`CGAffineTransformMakeTranslation(_:_:)`](cgaffinetransformmaketranslation(____)~cd48d9.md) — Returns an affine transformation matrix constructed from translation values you provide.

### Modifying Affine Transformations

- [`CGAffineTransformTranslate(_:_:_:)`](cgaffinetransformtranslate(______)~dbecf2.md) — Returns an affine transformation matrix constructed by translating an existing affine transform.
- [`CGAffineTransformScale(_:_:_:)`](cgaffinetransformscale(______)~660a1d.md) — Returns an affine transformation matrix constructed by scaling an existing affine transform.
- [`CGAffineTransformRotate(_:_:)`](cgaffinetransformrotate(____)~24b116.md) — Returns an affine transformation matrix constructed by rotating an existing affine transform.
- [`CGAffineTransformInvert(_:)`](cgaffinetransforminvert(__)~210a73.md) — Returns an affine transformation matrix constructed by inverting an existing affine transform.
- [`CGAffineTransformConcat(_:_:)`](cgaffinetransformconcat(____)~6e72b9.md) — Returns an affine transformation matrix constructed by combining two existing affine transforms.

### Applying Affine Transformations

- [`CGPointApplyAffineTransform(_:_:)`](cgpointapplyaffinetransform(____)~28f491.md) — Returns the point resulting from an affine transformation of an existing point.
- [`CGSizeApplyAffineTransform(_:_:)`](cgsizeapplyaffinetransform(____)~7bc325.md) — Returns the height and width resulting from a transformation of an existing height and width.
- [`CGRectApplyAffineTransform(_:_:)`](cgrectapplyaffinetransform(____)~fe223b.md) — Applies an affine transform to a rectangle.

### Evaluating Affine Transforms

- [`CGAffineTransformIsIdentity(_:)`](cgaffinetransformisidentity(__)~26f8b5.md) — Checks whether an affine transform is the identity transform.
- [`CGAffineTransformEqualToTransform(_:_:)`](cgaffinetransformequaltotransform(____)~81fbf5.md) — Checks whether two affine transforms are equal.

### Data Types

- [`CGAffineTransform`](../corefoundation/cgaffinetransform.md)

### Constants

- [`CGAffineTransformIdentity`](cgaffinetransformidentity.md) — The identity transform.

## See Also

### Related Documentation

- [Quartz 2D Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/drawingwithquartz2d/Introduction/Introduction.html#//apple_ref/doc/uid/TP30001066)
