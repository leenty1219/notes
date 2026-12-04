---
title: "init(patternBaseSpace:)"
path: /documentation/coregraphics/cgcolorspace/init(patternbasespace:)
url: https://developer.apple.com/documentation/coregraphics/cgcolorspace/init(patternbasespace:)
kind: init
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# init(patternBaseSpace:)

*Initializer*

Creates a pattern color space.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
init?(patternBaseSpace baseSpace: CGColorSpace?)
```

## Parameters

- `baseSpace`: For masking patterns, the underlying color space that specifies the colors to be painted through the mask. For color patterns, you should pass `NULL`.

## Return Value

A new pattern color space, or `NULL` if unsuccessful. In Objective-C, you’re responsible for releasing this object by calling [`CGColorSpaceRelease`](../cgcolorspacerelease.md).

## Discussion

For information on creating and using patterns, see [Quartz 2D Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/drawingwithquartz2d/Introduction/Introduction.html#//apple_ref/doc/uid/TP30001066) and [`CGPattern`](../cgpattern.md). Quartz retains the color space you pass in. Upon return, you may safely release it by calling [`CGColorSpaceRelease`](../cgcolorspacerelease.md).

## See Also

### Creating Color Spaces

- [`init(calibratedGrayWhitePoint:blackPoint:gamma:)`](init(calibratedgraywhitepoint_blackpoint_gamma_)~a38173.md) — Creates a calibrated grayscale color space.
- [`init(calibratedRGBWhitePoint:blackPoint:gamma:matrix:)`](init(calibratedrgbwhitepoint_blackpoint_gamma_matrix_)~158df5.md) — Creates a calibrated RGB color space.
- [`init(iccBasedNComponents:range:profile:alternate:)`](init(iccbasedncomponents_range_profile_alternate_)~94f483.md) — Creates a device-independent color space that is defined according to the ICC color profile specification.
- [`init(indexedBaseSpace:last:colorTable:)`](init(indexedbasespace_last_colortable_)~de1f1f.md) — Creates an indexed color space, consisting of colors specified by a color lookup table.
- [`init(labWhitePoint:blackPoint:range:)`](init(labwhitepoint_blackpoint_range_)~094084.md) — Creates a device-independent color space that is relative to human color perception, according to the CIE L*a*b* standard.
- [`init(name:)`](init(name_)~532708.md) — Creates a specified type of Quartz color space.
- [`init(platformColorSpaceRef:)`](init(platformcolorspaceref_)~2aa511.md) — Creates a platform-specific color space. *(deprecated)*
- [`init(iccData:)`](init(iccdata_)~44c971.md) — Creates an ICC-based color space using the ICC profile contained in the specified data.
- [`init(propertyListPlist:)`](init(propertylistplist_)~a68da4.md) — Creates a color space from a property list.
- [`CGColorSpaceCreateDeviceRGB()`](../cgcolorspacecreatedevicergb().md) — Creates a device-dependent RGB color space.
- [`CGColorSpaceCreateDeviceCMYK()`](../cgcolorspacecreatedevicecmyk().md) — Creates a device-dependent CMYK color space.
- [`CGColorSpaceCreateDeviceGray()`](../cgcolorspacecreatedevicegray().md) — Creates a device-dependent grayscale color space.
- [`init(iccProfileData:)`](init(iccprofiledata_)~7e46a6.md) — Creates an ICC-based color space using the ICC profile contained in the specified data. *(deprecated)*
