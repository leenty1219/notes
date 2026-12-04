---
title: "CGBitmapInfo"
path: /documentation/coregraphics/cgbitmapinfo
url: https://developer.apple.com/documentation/coregraphics/cgbitmapinfo
kind: struct
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGBitmapInfo

*Structure*

Component information for a bitmap image.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
struct CGBitmapInfo
```

## Overview

Applications that store pixel data in memory using ARGB format must take care in how they read data. If the code is not written correctly, it’s possible to misread the data which leads to colors or alpha that appear wrong. The byte order constants specify the byte ordering of pixel formats. To specify byte ordering, use a bitwise OR operator to combine the appropriate constant with the `bitmapInfo` parameter.

## Topics

### Constants

- [`alphaInfoMask`](cgbitmapinfo/alphainfomask.md) — The alpha information mask. Use this to extract alpha information that specifies whether a bitmap contains an alpha channel and how the alpha channel is generated. *(deprecated)*
- [`floatComponents`](cgbitmapinfo/floatcomponents.md) — The components of a bitmap are floating-point values. *(deprecated)*
- [`byteOrderMask`](cgbitmapinfo/byteordermask.md) — The byte ordering of pixel formats. *(deprecated)*
- [`byteOrderDefault`](cgbitmapinfo/byteorderdefault.md) — The default byte order. *(deprecated)*
- [`byteOrder16Little`](cgbitmapinfo/byteorder16little.md) — 16-bit, little endian format. *(deprecated)*
- [`byteOrder32Little`](cgbitmapinfo/byteorder32little.md) — 32-bit, little endian format. *(deprecated)*
- [`byteOrder16Big`](cgbitmapinfo/byteorder16big.md) — 16-bit, big endian format. *(deprecated)*
- [`byteOrder32Big`](cgbitmapinfo/byteorder32big.md) — 32-bit, big endian format. *(deprecated)*
- [`floatInfoMask`](cgbitmapinfo/floatinfomask.md) *(deprecated)*

### Initializers

- [`init(rawValue:)`](cgbitmapinfo/init(rawvalue_)~856649.md)
- [`init(_:)`](cgbitmapinfo/init(__)~00a2b9.md) *(deprecated)*
- [`init(alpha:component:byteOrder:)`](cgbitmapinfo/init(alpha_component_byteorder_)~c0da9a.md)
- [`init(alpha:component:byteOrder:pixelFormat:)`](cgbitmapinfo/init(alpha_component_byteorder_pixelformat_)~e89ca7.md)
- [`init(arrayLiteral:)`](cgbitmapinfo/init(arrayliteral_)~b77b41.md) *(deprecated)*

### Instance Properties

- [`alpha`](cgbitmapinfo/alpha.md)
- [`byteOrder`](cgbitmapinfo/byteorder.md)
- [`component`](cgbitmapinfo/component.md)
- [`isEmpty`](cgbitmapinfo/isempty.md) *(deprecated)*
- [`pixelFormat`](cgbitmapinfo/pixelformat.md)

### Instance Methods

- [`contains(_:)`](cgbitmapinfo/contains(__)~6f3567.md) *(deprecated)*
- [`formIntersection(_:)`](cgbitmapinfo/formintersection(__)~55c8a2.md) *(deprecated)*
- [`formSymmetricDifference(_:)`](cgbitmapinfo/formsymmetricdifference(__)~30d3a2.md) *(deprecated)*
- [`formUnion(_:)`](cgbitmapinfo/formunion(__)~9e2b1c.md) *(deprecated)*
- [`insert(_:)`](cgbitmapinfo/insert(__)~85d6ba.md) *(deprecated)*
- [`intersection(_:)`](cgbitmapinfo/intersection(__)~702b8e.md) *(deprecated)*
- [`isDisjoint(with:)`](cgbitmapinfo/isdisjoint(with_)~911b84.md) *(deprecated)*
- [`isSubset(of:)`](cgbitmapinfo/issubset(of_)~fd5a80.md) *(deprecated)*
- [`isSuperset(of:)`](cgbitmapinfo/issuperset(of_)~7a36f8.md) *(deprecated)*
- [`remove(_:)`](cgbitmapinfo/remove(__)~429b14.md) *(deprecated)*
- [`subtract(_:)`](cgbitmapinfo/subtract(__)~afc372.md) *(deprecated)*
- [`subtracting(_:)`](cgbitmapinfo/subtracting(__)~16d7a3.md) *(deprecated)*
- [`symmetricDifference(_:)`](cgbitmapinfo/symmetricdifference(__)~01860a.md) *(deprecated)*
- [`union(_:)`](cgbitmapinfo/union(__)~601923.md) *(deprecated)*
- [`update(with:)`](cgbitmapinfo/update(with_)~33e0c7.md) *(deprecated)*

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomReflectable`](../swift/customreflectable.md) — A type that explicitly supplies its own mirror.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Examining an image

- [`isMask`](cgimage/ismask.md) — Returns whether a bitmap image is an image mask.
- [`width`](cgimage/width.md) — Returns the width of a bitmap image, in pixels.
- [`height`](cgimage/height.md) — Returns the height of a bitmap image.
- [`bitsPerComponent`](cgimage/bitspercomponent.md) — Returns the number of bits allocated for a single color component of a bitmap image.
- [`bitsPerPixel`](cgimage/bitsperpixel.md) — Returns the number of bits allocated for a single pixel in a bitmap image.
- [`bytesPerRow`](cgimage/bytesperrow.md) — Returns the number of bytes allocated for a single row of a bitmap image.
- [`colorSpace`](cgimage/colorspace.md) — Return the color space for a bitmap image.
- [`alphaInfo`](cgimage/alphainfo.md) — Returns the alpha channel information for a bitmap image.
- [`CGImageAlphaInfo`](cgimagealphainfo.md) — Storage options for alpha component data.
- [`dataProvider`](cgimage/dataprovider.md) — Returns the data provider for a bitmap image or image mask.
- [`decode`](cgimage/decode.md) — Returns the decode array for a bitmap image.
- [`shouldInterpolate`](cgimage/shouldinterpolate.md) — Returns the interpolation setting for a bitmap image.
- [`renderingIntent`](cgimage/renderingintent.md) — Returns the rendering intent setting for a bitmap image.
- [`bitmapInfo`](cgimage/bitmapinfo.md) — Returns the bitmap information for a bitmap image.
- [`utType`](cgimage/uttype.md) — The Universal Type Identifier for the image.
