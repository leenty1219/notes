---
title: "init(name:)"
path: /documentation/coregraphics/cgcolorspace/init(name:)
url: https://developer.apple.com/documentation/coregraphics/cgcolorspace/init(name:)
kind: init
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# init(name:)

*Initializer*

Creates a specified type of Quartz color space.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
init?(name: CFString)
```

## Parameters

- `name`: A color space name. See [Accessing System-Defined Color Spaces](../cgcolorspace.md#Accessing-System-Defined-Color-Spaces) for a list of the valid Quartz-defined names.

## Return Value

A new generic color space, or `NULL` if unsuccessful. In Objective-C, you’re responsible for releasing this object by calling [`CGColorSpaceRelease`](../cgcolorspacerelease.md).

## Discussion

You can use this function to create a generic color space. For more information, see [Accessing System-Defined Color Spaces](../cgcolorspace.md#Accessing-System-Defined-Color-Spaces).

## See Also

### Related Documentation

- [`name`](name.md) — Returns the name used to create the specified color space.

### Creating Color Spaces

- [`init(calibratedGrayWhitePoint:blackPoint:gamma:)`](init(calibratedgraywhitepoint_blackpoint_gamma_)~a38173.md) — Creates a calibrated grayscale color space.
- [`init(calibratedRGBWhitePoint:blackPoint:gamma:matrix:)`](init(calibratedrgbwhitepoint_blackpoint_gamma_matrix_)~158df5.md) — Creates a calibrated RGB color space.
- [`init(iccBasedNComponents:range:profile:alternate:)`](init(iccbasedncomponents_range_profile_alternate_)~94f483.md) — Creates a device-independent color space that is defined according to the ICC color profile specification.
- [`init(indexedBaseSpace:last:colorTable:)`](init(indexedbasespace_last_colortable_)~de1f1f.md) — Creates an indexed color space, consisting of colors specified by a color lookup table.
- [`init(labWhitePoint:blackPoint:range:)`](init(labwhitepoint_blackpoint_range_)~094084.md) — Creates a device-independent color space that is relative to human color perception, according to the CIE L*a*b* standard.
- [`init(patternBaseSpace:)`](init(patternbasespace_)~2336ab.md) — Creates a pattern color space.
- [`init(platformColorSpaceRef:)`](init(platformcolorspaceref_)~2aa511.md) — Creates a platform-specific color space. *(deprecated)*
- [`init(iccData:)`](init(iccdata_)~44c971.md) — Creates an ICC-based color space using the ICC profile contained in the specified data.
- [`init(propertyListPlist:)`](init(propertylistplist_)~a68da4.md) — Creates a color space from a property list.
- [`CGColorSpaceCreateDeviceRGB()`](../cgcolorspacecreatedevicergb().md) — Creates a device-dependent RGB color space.
- [`CGColorSpaceCreateDeviceCMYK()`](../cgcolorspacecreatedevicecmyk().md) — Creates a device-dependent CMYK color space.
- [`CGColorSpaceCreateDeviceGray()`](../cgcolorspacecreatedevicegray().md) — Creates a device-dependent grayscale color space.
- [`init(iccProfileData:)`](init(iccprofiledata_)~7e46a6.md) — Creates an ICC-based color space using the ICC profile contained in the specified data. *(deprecated)*
