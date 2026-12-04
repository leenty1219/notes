---
title: "CIColor"
path: /documentation/coreimage/cicolor
url: https://developer.apple.com/documentation/coreimage/cicolor
kind: class
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+"
---

# CIColor

*Class*

The Core Image class that defines a color object.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+

```swift
class CIColor
```

## Mentioned in

- [Selectively Focusing on an Image](selectively-focusing-on-an-image.md)

## Overview

Use `CIColor` instances in conjunction with other Core Image classes, such as [`CIFilter`](cifilter-swift.class.md) and [`CIKernel`](cikernel.md). Many of the built-in Core Image filters have one or more `CIColor` inputs that you can set to affect the filter’s behavior.

### Color Model

A color is defined as a N-dimensional model where each dimension’s color component is represented by intensity values. A color component may also be referred to as a color channel. An RGB color model, for example, is three-dimensional and the red, green, and blue component intensities define each unique color.

### Color Space

A color is also defined by a color space that locates the axes of N-dimensional model within the greater volume of human perceivable colors.  Core Image uses `CGColorSpace` instances to specify a variety of different color spaces such as sRGB, P3, BT.2020, etc. The `CGColorSpace` also defines if the color space is coded linearly or in a non-linear perceptual curve. (For more information on `CGColorSpace` see [`CGColorSpace`](../coregraphics/cgcolorspace.md))

### Color Range

Standard dynamic range (SDR) color color component values range from `0.0` to `1.0`, with `0.0` representing an 0% of that component and `1.0` representing 100%. In contrast, high dynamic range (HDR) color values can be less than `0.0` (for more saturation) or greater than `1.0` (for more brightness).

### Color Opacity

`CIColor` instances also have an alpha component, which represents the opacity of the color, with 0.0 meaning completely transparent and 1.0 meaning completely opaque. If a color does not have an explicit alpha component, Core Image assumes that the alpha component equals 1.0. With `CIColor` that color components values are not premultiplied. So for example, a semi-transparent pure red `CIColor` is represented by RGB `1.0,0.0,0.0` and A `0.5`.  In contrast color components values in [`CIImage`](ciimage.md) buffers or read in [`CIKernel`](cikernel.md) samplers are premultiplied by default.

## Topics

### Initializing Color Objects

- [`init(cgColor:)`](cicolor/init(cgcolor_)-1hzk4~6be269.md) — Create a Core Image color object with a Core Graphics color object.
- [`init(color:)`](cicolor/init(color_)~2a42aa.md)
- [`init(red:green:blue:alpha:)`](cicolor/init(red_green_blue_alpha_)~e9cfc9.md) — Initialize a Core Image color object in the sRGB color space with the specified red, green, blue, and alpha component values.

### Creating Color Objects

- [`init(red:green:blue:)`](cicolor/init(red_green_blue_)~a78a5a.md) — Create a Core Image color object in the sRGB color space with the specified red, green, and blue component values.
- [`init(string:)`](cicolor/init(string_)~61b880.md) — Create a Core Image color object in the sRGB color space using a string containing the RGBA color component values.
- [`init(red:green:blue:colorSpace:)`](cicolor/init(red_green_blue_colorspace_)-2og6y~1b25cc.md) — Create a Core Image color object with the specified red, green, and blue component values as measured in the specified color space.
- [`init(red:green:blue:alpha:colorSpace:)`](cicolor/init(red_green_blue_alpha_colorspace_)-5mvff~27db6c.md) — Create a Core Image color object with the specified red, green, blue, and alpha component values as measured in the specified color space.

### Getting Color Components

- [`colorSpace`](cicolor/colorspace.md) — Returns the `CGColorSpace` associated with the color
- [`components`](cicolor/components.md) — Return a pointer to an array of `CGFloat` values including alpha.
- [`numberOfComponents`](cicolor/numberofcomponents.md) — Returns the color components of the color including alpha.
- [`red`](cicolor/red-swift.property.md) — Returns the unpremultiplied red component of the color.
- [`green`](cicolor/green-swift.property.md) — Returns the unpremultiplied green component of the color.
- [`blue`](cicolor/blue-swift.property.md) — Returns the unpremultiplied blue component of the color.
- [`alpha`](cicolor/alpha.md) — Returns the alpha value of the color.
- [`stringRepresentation`](cicolor/stringrepresentation.md) — Returns a formatted string with the unpremultiplied color and alpha components of the color.

### Creating a CIColor Object with Preset Components

- [`black`](cicolor/black.md) — Returns a singleton Core Image color instance in the sRGB color space with RGB values `0,0,0` and alpha value `1`.
- [`blue`](cicolor/blue-swift.type.property.md) — Returns a singleton Core Image color instance in the sRGB color space with RGB values `0,0,1` and alpha value `1`.
- [`clear`](cicolor/clear.md) — Returns a singleton Core Image color instance in the sRGB color space with RGB values `0,0,0` and alpha value `0`.
- [`cyan`](cicolor/cyan.md) — Returns a singleton Core Image color instance in the sRGB color space with RGB values `0,1,1` and alpha value `1`.
- [`gray`](cicolor/gray.md) — Returns a singleton Core Image color instance in the sRGB color space with RGB values `0.5,0.5,0.5` and alpha value `1`.
- [`green`](cicolor/green-swift.type.property.md) — Returns a singleton Core Image color instance in the sRGB color space with RGB values `0,1,0` and alpha value `1`.
- [`magenta`](cicolor/magenta.md) — Returns a singleton Core Image color instance in the sRGB color space with RGB values `1,0,1` and alpha value `1`.
- [`red`](cicolor/red-swift.type.property.md) — Returns a singleton Core Image color instance in the sRGB color space with RGB values `1,0,0` and alpha value `1`.
- [`white`](cicolor/white.md) — Returns a singleton Core Image color instance in the sRGB color space with RGB values `1,1,1` and alpha value `1`.
- [`yellow`](cicolor/yellow.md) — Returns a singleton Core Image color instance in the sRGB color space with RGB values `1,1,0` and alpha value `1`.

### Initializers

- [`init(CGColor:)`](cicolor/init(cgcolor_)-2n26w~dfface.md)
- [`init(CGColor:)`](cicolor/init(cgcolor_)-2nx98~847476.md)
- [`init(coder:)`](cicolor/init(coder_)~4dd5ba.md)
- [`init(red:green:blue:alpha:colorSpace:)`](cicolor/init(red_green_blue_alpha_colorspace_)-8yg0z~37f69d.md) — Initialize a Core Image color object with the specified red, green, and blue component values as measured in the specified color space.
- [`init(red:green:blue:colorSpace:)`](cicolor/init(red_green_blue_colorspace_)-6d8o~0074f6.md) — Initialize a Core Image color object with the specified red, green, and blue component values as measured in the specified color space.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Filters

- [`CIFilter`](cifilter-swift.class.md) — An image processor that produces an image by manipulating one or more input images or by generating new image data.
- [`CIRAWFilter`](cirawfilter.md) — A filter subclass that produces an image by manipulating RAW image sensor data from a digital camera or scanner.
- [`CIVector`](civector.md) — The Core Image class that defines a vector object.
