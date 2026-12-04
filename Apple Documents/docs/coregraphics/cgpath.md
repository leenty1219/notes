---
title: "CGPath"
path: /documentation/coregraphics/cgpath
url: https://developer.apple.com/documentation/coregraphics/cgpath
kind: class
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGPath

*Class*

An immutable graphics path: a mathematical description of shapes or lines to be drawn in a graphics context.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CGPath
```

## Overview

Neither `CGPath` nor [`CGMutablePath`](cgmutablepath.md) define functions to draw a path. To draw a Core Graphics path to a graphics context, you add the path to the graphics context by calling [`addPath(_:)`](cgcontext/addpath(__)~47b8b4.md) and then call one of the context’s drawing functions—see [`CGContext`](cgcontext.md).

Each figure in the graphics path is constructed with a connected set of lines and Bézier curves, called a *subpath*. A subpath has an ordered set of *path elements* that represent single steps in the construction of the subpath. (For example, a line segment from one corner of a rectangle to another corner is a path element. Every subpath includes a *starting point*, which is the first point in the subpath. The path also maintains a *current point*, which is the last point in the last subpath.

## Topics

### Creating Graphics Paths

- [`init(rect:transform:)`](cgpath/init(rect_transform_)~ce8187.md) — Create an immutable path of a rectangle.
- [`init(ellipseIn:transform:)`](cgpath/init(ellipsein_transform_)~5b7004.md) — Create an immutable path of an ellipse.
- [`init(roundedRect:cornerWidth:cornerHeight:transform:)`](cgpath/init(roundedrect_cornerwidth_cornerheight_transform_)~084c43.md) — Create an immutable path of a rounded rectangle.

### Copying a Graphics Path

- [`copy()`](cgpath/copy().md) — Creates an immutable copy of a graphics path.
- [`copy(using:)`](cgpath/copy(using_)~2fbdc4.md) — Creates an immutable copy of a graphics path transformed by a transformation matrix.
- [`copy(dashingWithPhase:lengths:transform:)`](cgpath/copy(dashingwithphase_lengths_transform_)~452314.md) — Returns a new path equivalent to the results of drawing the path with a dashed stroke.
- [`copy(strokingWithWidth:lineCap:lineJoin:miterLimit:transform:)`](cgpath/copy(strokingwithwidth_linecap_linejoin_miterlimit_transform_)~b936db.md) — Returns a new path equivalent to the results of drawing the path with a solid stroke.
- [`mutableCopy()`](cgpath/mutablecopy().md) — Creates a mutable copy of an existing graphics path.
- [`mutableCopy(using:)`](cgpath/mutablecopy(using_)~f43718.md) — Creates a mutable copy of a graphics path transformed by a transformation matrix.

### Examining a Graphics Path

- [`boundingBox`](cgpath/boundingbox.md) — Returns the bounding box containing all points in a graphics path.
- [`boundingBoxOfPath`](cgpath/boundingboxofpath.md) — Returns the bounding box of a graphics path.
- [`currentPoint`](cgpath/currentpoint.md) — Returns the current point in a graphics path.
- [`contains(_:using:transform:)`](cgpath/contains(__using_transform_)~04f7de.md) — Returns whether the specified point is interior to the path.
- [`isEmpty`](cgpath/isempty.md) — Indicates whether or not a graphics path is empty.
- [`isRect(_:)`](cgpath/isrect(__)~38d7a5.md) — Indicates whether or not a graphics path represents a rectangle.

### Applying a Function to the Elements of a Path

- [`apply(info:function:)`](cgpath/apply(info_function_)~ac368e.md) — For each element in a graphics path, calls a custom applier function.
- [`CGPathApplierFunction`](cgpathapplierfunction.md) — Defines a callback function that can view an element in a graphics path.
- [`CGPathElement`](cgpathelement.md) — A data structure that provides information about a path element.
- [`CGPathElementType`](cgpathelementtype.md) — The type of element found in a path.

### Working with Core Foundation Types

- [`typeID`](cgpath/typeid.md) — Returns the Core Foundation type identifier for Core Graphics paths.

### Instance Methods

- [`applyWithBlock(_:)`](cgpath/applywithblock(__)~417273.md)
- [`componentsSeparated(using:)`](cgpath/componentsseparated(using_)~a59d54.md)
- [`flattened(threshold:)`](cgpath/flattened(threshold_)~6225b8.md)
- [`intersection(_:using:)`](cgpath/intersection(__using_)~cb84b0.md)
- [`intersects(_:using:)`](cgpath/intersects(__using_)~04b281.md)
- [`lineIntersection(_:using:)`](cgpath/lineintersection(__using_)~830f40.md)
- [`lineSubtracting(_:using:)`](cgpath/linesubtracting(__using_)~98fa28.md)
- [`normalized(using:)`](cgpath/normalized(using_)~fa40f3.md)
- [`subtracting(_:using:)`](cgpath/subtracting(__using_)~ae5791.md)
- [`symmetricDifference(_:using:)`](cgpath/symmetricdifference(__using_)~880e51.md)
- [`union(_:using:)`](cgpath/union(__using_)~3d9693.md)

## Relationships

### Inherited By

- [`CGMutablePath`](cgmutablepath.md) — A mutable graphics path: a mathematical description of shapes or lines to be drawn in a graphics context.

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Related Documentation

- [Quartz 2D Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/drawingwithquartz2d/Introduction/Introduction.html#//apple_ref/doc/uid/TP30001066)

### 2D Drawing

- [`CGContext`](cgcontext.md) — A Quartz 2D drawing environment.
- [`CGImage`](cgimage.md) — A bitmap image or image mask.
- [`CGMutablePath`](cgmutablepath.md) — A mutable graphics path: a mathematical description of shapes or lines to be drawn in a graphics context.
- [`CGLayer`](cglayer.md) — An offscreen context for reusing content drawn with Core Graphics.
