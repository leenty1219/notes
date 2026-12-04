---
title: "init(indexedBaseSpace:last:colorTable:)"
path: /documentation/coregraphics/cgcolorspace/init(indexedbasespace:last:colortable:)
url: https://developer.apple.com/documentation/coregraphics/cgcolorspace/init(indexedbasespace:last:colortable:)
kind: init
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# init(indexedBaseSpace:last:colorTable:)

*Initializer*

Creates an indexed color space, consisting of colors specified by a color lookup table.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
init?(indexedBaseSpace baseSpace: CGColorSpace, last lastIndex: Int, colorTable: UnsafePointer<UInt8>)
```

## Parameters

- `baseSpace`: The color space on which the color table is based.
- `lastIndex`: The maximum valid index value for the color table. The value must be less than or equal to 255.
- `colorTable`: An array of `m*(lastIndex+1)` bytes, where `m` is the number of color components in the base color space. Each byte is an unsigned integer in the range `0` to `255` that is scaled to the range of the corresponding color component in the base color space.

## Return Value

A new indexed color space object, or `NULL` if unsuccessful. In Objective-C, you’re responsible for releasing this object by calling [`CGColorSpaceRelease`](../cgcolorspacerelease.md).

## Discussion

An indexed color space contains a color table with up to 255 entries, and a base color space to which the color table entries are mapped. Each entry in the color table specifies one color in the base color space. A value in an indexed color space is treated as an index into the color table of the color space. The data in the table is in meshed format. (For example, for an RGB color space the values are R, G, B, R, G, B, and so on.)

## See Also

### Creating Color Spaces

- [`init(calibratedGrayWhitePoint:blackPoint:gamma:)`](init(calibratedgraywhitepoint_blackpoint_gamma_)~a38173.md) — Creates a calibrated grayscale color space.
- [`init(calibratedRGBWhitePoint:blackPoint:gamma:matrix:)`](init(calibratedrgbwhitepoint_blackpoint_gamma_matrix_)~158df5.md) — Creates a calibrated RGB color space.
- [`init(iccBasedNComponents:range:profile:alternate:)`](init(iccbasedncomponents_range_profile_alternate_)~94f483.md) — Creates a device-independent color space that is defined according to the ICC color profile specification.
- [`init(labWhitePoint:blackPoint:range:)`](init(labwhitepoint_blackpoint_range_)~094084.md) — Creates a device-independent color space that is relative to human color perception, according to the CIE L*a*b* standard.
- [`init(patternBaseSpace:)`](init(patternbasespace_)~2336ab.md) — Creates a pattern color space.
- [`init(name:)`](init(name_)~532708.md) — Creates a specified type of Quartz color space.
- [`init(platformColorSpaceRef:)`](init(platformcolorspaceref_)~2aa511.md) — Creates a platform-specific color space. *(deprecated)*
- [`init(iccData:)`](init(iccdata_)~44c971.md) — Creates an ICC-based color space using the ICC profile contained in the specified data.
- [`init(propertyListPlist:)`](init(propertylistplist_)~a68da4.md) — Creates a color space from a property list.
- [`CGColorSpaceCreateDeviceRGB()`](../cgcolorspacecreatedevicergb().md) — Creates a device-dependent RGB color space.
- [`CGColorSpaceCreateDeviceCMYK()`](../cgcolorspacecreatedevicecmyk().md) — Creates a device-dependent CMYK color space.
- [`CGColorSpaceCreateDeviceGray()`](../cgcolorspacecreatedevicegray().md) — Creates a device-dependent grayscale color space.
- [`init(iccProfileData:)`](init(iccprofiledata_)~7e46a6.md) — Creates an ICC-based color space using the ICC profile contained in the specified data. *(deprecated)*
