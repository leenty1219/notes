---
title: "CGColorSpaceModel"
path: /documentation/coregraphics/cgcolorspacemodel
url: https://developer.apple.com/documentation/coregraphics/cgcolorspacemodel
kind: enum
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGColorSpaceModel

*Enumeration*

Models for color spaces.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CGColorSpaceModel
```

## Topics

### Constants

- [`CGColorSpaceModel.unknown`](cgcolorspacemodel/unknown.md) — An unknown color space model.
- [`CGColorSpaceModel.monochrome`](cgcolorspacemodel/monochrome.md) — A monochrome color space model.
- [`CGColorSpaceModel.rgb`](cgcolorspacemodel/rgb.md) — An RGB color space model.
- [`CGColorSpaceModel.cmyk`](cgcolorspacemodel/cmyk.md) — A CMYK color space model.
- [`CGColorSpaceModel.lab`](cgcolorspacemodel/lab.md) — A Lab color space model.
- [`CGColorSpaceModel.deviceN`](cgcolorspacemodel/devicen.md) — A DeviceN color space model.
- [`CGColorSpaceModel.indexed`](cgcolorspacemodel/indexed.md) — An indexed color space model.
- [`CGColorSpaceModel.pattern`](cgcolorspacemodel/pattern.md) — A pattern color space model.
- [`CGColorSpaceModel.XYZ`](cgcolorspacemodel/xyz.md) — An XYZ color space model.

### Initializers

- [`init(rawValue:)`](cgcolorspacemodel/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Examining a Color Space

- [`baseColorSpace`](cgcolorspace/basecolorspace.md) — Returns the base color space of a pattern or indexed color space.
- [`numberOfComponents`](cgcolorspace/numberofcomponents.md) — Returns the number of color components in a color space.
- [`model`](cgcolorspace/model.md) — Returns the color space model of the provided color space.
- [`colorTable`](cgcolorspace/colortable.md) — The entries in the color table of an indexed color space.
- [`copyICCData()`](cgcolorspace/copyiccdata().md) — Returns a copy of the ICC profile data of the provided color space.
- [`copyPropertyList()`](cgcolorspace/copypropertylist().md) — Returns a copy of the color space’s properties.
- [`iccData`](cgcolorspace/iccdata.md) — Returns a copy of the ICC profile of the provided color space. *(deprecated)*
- [`name`](cgcolorspace/name.md) — Returns the name used to create the specified color space.
- [`supportsOutput`](cgcolorspace/supportsoutput.md) — Returns a Boolean indicating whether the color space can be used as a destination color space.
- [`isWideGamutRGB`](cgcolorspace/iswidegamutrgb.md) — Returns whether the RGB color space covers a significant portion of the NTSC color gamut.
