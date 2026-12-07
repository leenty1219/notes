---
title: "CGColorSpaceCreateDeviceRGB()"
path: /documentation/coregraphics/cgcolorspacecreatedevicergb()
url: https://developer.apple.com/documentation/coregraphics/cgcolorspacecreatedevicergb()
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGColorSpaceCreateDeviceRGB()

*Function*

Creates a device-dependent RGB color space.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGColorSpaceCreateDeviceRGB() -> CGColorSpace
```

## Return Value

A device-dependent RGB color space. In Objective-C, you’re responsible for releasing this object by calling [`CGColorSpaceRelease`](cgcolorspacerelease.md). If unsuccessful, returns `NULL`.

## Discussion

Colors in a device-dependent color space are not transformed or otherwise modified when displayed on an output device—that is, there is no attempt to maintain the visual appearance of a color. As a consequence, colors in a device color space often appear different when displayed on different output devices. For this reason, device color spaces are not recommended when color preservation is important.

## See Also

### Creating Color Spaces

- [`init(calibratedGrayWhitePoint:blackPoint:gamma:)`](cgcolorspace/init(calibratedgraywhitepoint_blackpoint_gamma_)~a38173.md) — Creates a calibrated grayscale color space.
- [`init(calibratedRGBWhitePoint:blackPoint:gamma:matrix:)`](cgcolorspace/init(calibratedrgbwhitepoint_blackpoint_gamma_matrix_)~158df5.md) — Creates a calibrated RGB color space.
- [`init(iccBasedNComponents:range:profile:alternate:)`](cgcolorspace/init(iccbasedncomponents_range_profile_alternate_)~94f483.md) — Creates a device-independent color space that is defined according to the ICC color profile specification.
- [`init(indexedBaseSpace:last:colorTable:)`](cgcolorspace/init(indexedbasespace_last_colortable_)~de1f1f.md) — Creates an indexed color space, consisting of colors specified by a color lookup table.
- [`init(labWhitePoint:blackPoint:range:)`](cgcolorspace/init(labwhitepoint_blackpoint_range_)~094084.md) — Creates a device-independent color space that is relative to human color perception, according to the CIE L*a*b* standard.
- [`init(patternBaseSpace:)`](cgcolorspace/init(patternbasespace_)~2336ab.md) — Creates a pattern color space.
- [`init(name:)`](cgcolorspace/init(name_)~532708.md) — Creates a specified type of Quartz color space.
- [`init(platformColorSpaceRef:)`](cgcolorspace/init(platformcolorspaceref_)~2aa511.md) — Creates a platform-specific color space. *(deprecated)*
- [`init(iccData:)`](cgcolorspace/init(iccdata_)~44c971.md) — Creates an ICC-based color space using the ICC profile contained in the specified data.
- [`init(propertyListPlist:)`](cgcolorspace/init(propertylistplist_)~a68da4.md) — Creates a color space from a property list.
- [`CGColorSpaceCreateDeviceCMYK()`](cgcolorspacecreatedevicecmyk().md) — Creates a device-dependent CMYK color space.
- [`CGColorSpaceCreateDeviceGray()`](cgcolorspacecreatedevicegray().md) — Creates a device-dependent grayscale color space.
- [`init(iccProfileData:)`](cgcolorspace/init(iccprofiledata_)~7e46a6.md) — Creates an ICC-based color space using the ICC profile contained in the specified data. *(deprecated)*
