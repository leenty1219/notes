---
title: "init(labWhitePoint:blackPoint:range:)"
path: /documentation/coregraphics/cgcolorspace/init(labwhitepoint:blackpoint:range:)
url: https://developer.apple.com/documentation/coregraphics/cgcolorspace/init(labwhitepoint:blackpoint:range:)
kind: init
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# init(labWhitePoint:blackPoint:range:)

*Initializer*

Creates a device-independent color space that is relative to human color perception, according to the CIE L*a*b* standard.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
init?(labWhitePoint whitePoint: UnsafePointer<CGFloat>, blackPoint: UnsafePointer<CGFloat>?, range: UnsafePointer<CGFloat>?)
```

## Parameters

- `whitePoint`: An array of 3 numbers that specify the tristimulus value, in the CIE 1931 XYZ-space, of the diffuse white point.
- `blackPoint`: An array of 3 numbers that specify the tristimulus value, in CIE 1931 XYZ-space, of the diffuse black point.
- `range`: An array of 4 numbers that specify the range of valid values for the a* and b* components of the color space. The a* component represents values running from green to red, and the b* component represents values running from blue to yellow.

## Return Value

A new L*a*b* color space, or `NULL` if unsuccessful. In Objective-C, you’re responsible for releasing this object by calling [`CGColorSpaceRelease`](../cgcolorspacerelease.md).

## Discussion

The CIE L*a*b* space is a nonlinear transformation of the Munsell color notation system (a system which specifies colors by hue, value, and saturation—or “chroma”—values), designed to match perceived color difference with quantitative distance in color space. The L* component represents the lightness value, the a* component represents values running from green to red, and the b* component represents values running from blue to yellow. This roughly corresponds to the way the human brain is thought to decode colors. Colors in a device-independent color space should appear the same when displayed on different devices, to the extent that the capabilities of the device allow.

## See Also

### Creating Color Spaces

- [`init(calibratedGrayWhitePoint:blackPoint:gamma:)`](init(calibratedgraywhitepoint_blackpoint_gamma_)~a38173.md) — Creates a calibrated grayscale color space.
- [`init(calibratedRGBWhitePoint:blackPoint:gamma:matrix:)`](init(calibratedrgbwhitepoint_blackpoint_gamma_matrix_)~158df5.md) — Creates a calibrated RGB color space.
- [`init(iccBasedNComponents:range:profile:alternate:)`](init(iccbasedncomponents_range_profile_alternate_)~94f483.md) — Creates a device-independent color space that is defined according to the ICC color profile specification.
- [`init(indexedBaseSpace:last:colorTable:)`](init(indexedbasespace_last_colortable_)~de1f1f.md) — Creates an indexed color space, consisting of colors specified by a color lookup table.
- [`init(patternBaseSpace:)`](init(patternbasespace_)~2336ab.md) — Creates a pattern color space.
- [`init(name:)`](init(name_)~532708.md) — Creates a specified type of Quartz color space.
- [`init(platformColorSpaceRef:)`](init(platformcolorspaceref_)~2aa511.md) — Creates a platform-specific color space. *(deprecated)*
- [`init(iccData:)`](init(iccdata_)~44c971.md) — Creates an ICC-based color space using the ICC profile contained in the specified data.
- [`init(propertyListPlist:)`](init(propertylistplist_)~a68da4.md) — Creates a color space from a property list.
- [`CGColorSpaceCreateDeviceRGB()`](../cgcolorspacecreatedevicergb().md) — Creates a device-dependent RGB color space.
- [`CGColorSpaceCreateDeviceCMYK()`](../cgcolorspacecreatedevicecmyk().md) — Creates a device-dependent CMYK color space.
- [`CGColorSpaceCreateDeviceGray()`](../cgcolorspacecreatedevicegray().md) — Creates a device-dependent grayscale color space.
- [`init(iccProfileData:)`](init(iccprofiledata_)~7e46a6.md) — Creates an ICC-based color space using the ICC profile contained in the specified data. *(deprecated)*
