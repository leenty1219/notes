---
title: "CGColorSpace"
path: /documentation/coregraphics/cgcolorspace
url: https://developer.apple.com/documentation/coregraphics/cgcolorspace
kind: class
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGColorSpace

*Class*

A profile that specifies how to interpret a color value for display.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CGColorSpace
```

## Overview

A color space is multi-dimensional, and each dimension represents a specific color component. For example, the colors in an RGB color space have three dimensions or components—red, green, and blue. The intensity of each component is represented by floating point values—their range and meaning depends on the color space in question.

Different types of devices (scanners, monitors, printers) operate within different color spaces (RGB, CMYK, grayscale). Additionally, two devices of the same type (for example, color displays from different manufacturers) may operate within the same kind of color space, yet still produce a different range of colors, or gamut. Color spaces that are correctly specified ensure that an image has a consistent appearance regardless of the output device.

Core Graphics supports several kinds of color spaces:

- Calibrated color spaces ensure that colors appear the same when displayed on different devices. The visual appearance of the color is preserved, as far as the capabilities of the device allow.
- Device-dependent color spaces are tied to the system of color representation of a particular device. Device color spaces are not recommended when high-fidelity color preservation is important.
- Special color spaces—indexed and pattern. An indexed color space contains a color table with up to 256 entries and a base color space to which the color table entries are mapped. Each entry in the color table specifies one color in the base color space. A pattern color space is used when stroking or filling with a pattern.

## Topics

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
- [`CGColorSpaceCreateDeviceRGB()`](cgcolorspacecreatedevicergb().md) — Creates a device-dependent RGB color space.
- [`CGColorSpaceCreateDeviceCMYK()`](cgcolorspacecreatedevicecmyk().md) — Creates a device-dependent CMYK color space.
- [`CGColorSpaceCreateDeviceGray()`](cgcolorspacecreatedevicegray().md) — Creates a device-dependent grayscale color space.
- [`init(iccProfileData:)`](cgcolorspace/init(iccprofiledata_)~7e46a6.md) — Creates an ICC-based color space using the ICC profile contained in the specified data. *(deprecated)*

### Examining a Color Space

- [`baseColorSpace`](cgcolorspace/basecolorspace.md) — Returns the base color space of a pattern or indexed color space.
- [`numberOfComponents`](cgcolorspace/numberofcomponents.md) — Returns the number of color components in a color space.
- [`model`](cgcolorspace/model.md) — Returns the color space model of the provided color space.
- [`CGColorSpaceModel`](cgcolorspacemodel.md) — Models for color spaces.
- [`colorTable`](cgcolorspace/colortable.md) — The entries in the color table of an indexed color space.
- [`copyICCData()`](cgcolorspace/copyiccdata().md) — Returns a copy of the ICC profile data of the provided color space.
- [`copyPropertyList()`](cgcolorspace/copypropertylist().md) — Returns a copy of the color space’s properties.
- [`iccData`](cgcolorspace/iccdata.md) — Returns a copy of the ICC profile of the provided color space. *(deprecated)*
- [`name`](cgcolorspace/name.md) — Returns the name used to create the specified color space.
- [`supportsOutput`](cgcolorspace/supportsoutput.md) — Returns a Boolean indicating whether the color space can be used as a destination color space.
- [`isWideGamutRGB`](cgcolorspace/iswidegamutrgb.md) — Returns whether the RGB color space covers a significant portion of the NTSC color gamut.

### Accessing System-Defined Color Spaces

- [`displayP3`](cgcolorspace/displayp3.md) — The Display P3 color space, created by Apple.
- [`displayP3_HLG`](cgcolorspace/displayp3_hlg.md) — The Display P3 color space, using the HLG transfer function.
- [`displayP3_PQ_EOTF`](cgcolorspace/displayp3_pq_eotf.md) — The Display P3 color space, using the PQ transfer function. *(deprecated)*
- [`extendedLinearDisplayP3`](cgcolorspace/extendedlineardisplayp3.md) — The Display P3 color space with a linear transfer function and extended-range values.
- [`sRGB`](cgcolorspace/srgb.md) — The standard Red Green Blue (sRGB) color space.
- [`linearSRGB`](cgcolorspace/linearsrgb.md) — The sRGB color space with a linear transfer function.
- [`extendedSRGB`](cgcolorspace/extendedsrgb.md) — The extended sRGB color space.
- [`extendedLinearSRGB`](cgcolorspace/extendedlinearsrgb.md) — The sRGB color space with a linear transfer function and extended-range values.
- [`genericGrayGamma2_2`](cgcolorspace/genericgraygamma2_2.md) — The generic gray color space that has an exponential transfer function with a power of 2.2.
- [`extendedGray`](cgcolorspace/extendedgray.md) — The extended gray color space.
- [`linearGray`](cgcolorspace/lineargray.md) — The gray color space using a linear transfer function.
- [`extendedLinearGray`](cgcolorspace/extendedlineargray.md) — The extended gray color space with a linear transfer function.
- [`genericCMYK`](cgcolorspace/genericcmyk.md) — The generic CMYK color space.
- [`genericRGBLinear`](cgcolorspace/genericrgblinear.md) — The generic RGB color space with a linear transfer function.
- [`genericXYZ`](cgcolorspace/genericxyz.md) — The XYZ color space, as defined by the CIE 1931 standard.
- [`genericLab`](cgcolorspace/genericlab.md) — The generic LAB color space.
- [`acescgLinear`](cgcolorspace/acescglinear.md) — The ACEScg color space.
- [`adobeRGB1998`](cgcolorspace/adobergb1998.md) — The Adobe RGB (1998) color space.
- [`dcip3`](cgcolorspace/dcip3.md) — The DCI P3 color space, which is the digital cinema standard.
- [`itur_709`](cgcolorspace/itur_709.md) — The recommendation of the International Telecommunication Union (ITU) Radiocommunication sector for the BT.709 color space.
- [`rommrgb`](cgcolorspace/rommrgb.md) — The Reference Output Medium Metric (ROMM) RGB color space.
- [`itur_2020`](cgcolorspace/itur_2020.md) — The recommendation of the International Telecommunication Union (ITU) Radiocommunication sector for the BT.2020 color space.
- [`itur_2020_HLG`](cgcolorspace/itur_2020_hlg.md) — The recommendation of the International Telecommunication Union (ITU) Radiocommunication sector for the BT.2020 color space, with the HLG transfer function. *(deprecated)*
- [`itur_2020_PQ_EOTF`](cgcolorspace/itur_2020_pq_eotf.md) — The recommendation of the International Telecommunication Union (ITU) Radiocommunication sector for the BT.2020 color space, with the PQ transfer function. *(deprecated)*
- [`extendedLinearITUR_2020`](cgcolorspace/extendedlinearitur_2020.md) — The recommendation of the International Telecommunication Union (ITU) Radiocommunication sector for the BT.2020 color space, with a linear transfer function and extended range values.
- [`coreMedia709`](cgcolorspace/coremedia709.md)
- [`displayP3_PQ`](cgcolorspace/displayp3_pq.md)
- [`extendedDisplayP3`](cgcolorspace/extendeddisplayp3.md)
- [`extendedITUR_2020`](cgcolorspace/extendeditur_2020.md)
- [`itur_2020_PQ`](cgcolorspace/itur_2020_pq.md) *(deprecated)*
- [`itur_2020_sRGBGamma`](cgcolorspace/itur_2020_srgbgamma.md)
- [`itur_2100_HLG`](cgcolorspace/itur_2100_hlg.md)
- [`itur_2100_PQ`](cgcolorspace/itur_2100_pq.md)
- [`itur_709_HLG`](cgcolorspace/itur_709_hlg.md)
- [`itur_709_PQ`](cgcolorspace/itur_709_pq.md)
- [`linearDisplayP3`](cgcolorspace/lineardisplayp3.md)
- [`linearITUR_2020`](cgcolorspace/linearitur_2020.md)

### Working with Core Foundation Types

- [`typeID`](cgcolorspace/typeid.md) — Returns the Core Foundation type identifier for Quartz color spaces.

### Data Types

- [`CGColorRenderingIntent`](cgcolorrenderingintent.md) — Handling options for colors that are not located within the destination color space of a graphics context.

### Instance Methods

- [`isHDR()`](cgcolorspace/ishdr().md)

## Relationships

### Conforms To

- [`CVAttachmentValueRepresentable`](../corevideo/cvattachmentvaluerepresentable.md) — Allows Swift types to be used as buffer attachment value.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Related Documentation

- [Quartz 2D Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/drawingwithquartz2d/Introduction/Introduction.html#//apple_ref/doc/uid/TP30001066)

### Colors and Fonts

- [`CGColor`](cgcolor.md) — A set of components that define a color, with a color space specifying how to interpret them.
- [`CGColorConversionInfo`](cgcolorconversioninfo.md) — An object that describes how to convert between color spaces for use by other system services.
- [`CGFont`](cgfont.md) — A set of character glyphs and layout information for drawing text.
