---
title: "CGGradient"
path: /documentation/coregraphics/cggradient
url: https://developer.apple.com/documentation/coregraphics/cggradient
kind: class
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGGradient

*Class*

A definition for a smooth transition between colors for drawing radial and axial gradient fills.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CGGradient
```

## Overview

A gradient defines a smooth transition between colors across an area. A `CGGradient` has a color space, two or more colors, and a location for each color. The color space cannot be a pattern or indexed color space, otherwise it can be any Core Graphics color space ([`CGColorSpace`](cgcolorspace.md)).

Colors can be provided as component values (such as red, green, blue) or as Core Graphics color objects ([`CGColor`](cgcolor.md)). Component values can vary from 0.0 to 1.0, designating the proportion of the component present in the color.

A location is a normalized value. When it comes time to paint the gradient, Core Graphics maps the normalized location values to the points in coordinate space that you provide.

For more precise control over gradients, see [`CGShading`](cgshading.md).

## Topics

### Creating Gradient Instances

- [`init(colorSpace:colorComponents:locations:count:)`](cggradient/init(colorspace_colorcomponents_locations_count_)~afb646.md) — Creates a CGGradient object from a color space and the provided color components and locations.
- [`init(colorsSpace:colors:locations:)`](cggradient/init(colorsspace_colors_locations_)~541a39.md) — Creates a gradient object from a color space and the provided color objects and locations.

### Working with Core Foundation Types

- [`typeID`](cggradient/typeid.md) — Returns the Core Foundation type identifier for CGGradient objects.

### Initializers

- [`init(headroom:colorSpace:colorComponents:locations:count:)`](cggradient/init(headroom_colorspace_colorcomponents_locations_count_)~ece233.md)

### Instance Properties

- [`contentHeadroom`](cggradient/contentheadroom.md)

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Utility and Support Classes

- [`CGDataConsumer`](cgdataconsumer.md) — An abstraction for data-writing tasks that eliminates the need to manage a raw memory buffer.
- [`CGDataProvider`](cgdataprovider.md) — An abstraction for data-reading tasks that eliminates the need to manage a raw memory buffer.
- [`CGShading`](cgshading.md) — A definition for a smooth transition between colors, controlled by a custom function you provide, for drawing radial and axial gradient fills.
- [`CGFunction`](cgfunction.md) — A general facility for defining and using callback functions.
- [`CGPattern`](cgpattern.md) — A 2D pattern to be used for drawing graphics paths.
