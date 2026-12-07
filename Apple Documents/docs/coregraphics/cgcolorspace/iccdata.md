---
title: "iccData"
path: /documentation/coregraphics/cgcolorspace/iccdata
url: https://developer.apple.com/documentation/coregraphics/cgcolorspace/iccdata
kind: property
module: Core Graphics
platforms: "iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.5+ (deprecated 10.13), tvOS (deprecated 11.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 4.0)"
---

# iccData

*Instance Property*

Returns a copy of the ICC profile of the provided color space.

**Availability:** iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.5+ (deprecated 10.13), tvOS (deprecated 11.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 4.0)

```swift
var iccData: CFData? { get }
```

## See Also

### Examining a Color Space

- [`baseColorSpace`](basecolorspace.md) — Returns the base color space of a pattern or indexed color space.
- [`numberOfComponents`](numberofcomponents.md) — Returns the number of color components in a color space.
- [`model`](model.md) — Returns the color space model of the provided color space.
- [`CGColorSpaceModel`](../cgcolorspacemodel.md) — Models for color spaces.
- [`colorTable`](colortable.md) — The entries in the color table of an indexed color space.
- [`copyICCData()`](copyiccdata().md) — Returns a copy of the ICC profile data of the provided color space.
- [`copyPropertyList()`](copypropertylist().md) — Returns a copy of the color space’s properties.
- [`name`](name.md) — Returns the name used to create the specified color space.
- [`supportsOutput`](supportsoutput.md) — Returns a Boolean indicating whether the color space can be used as a destination color space.
- [`isWideGamutRGB`](iswidegamutrgb.md) — Returns whether the RGB color space covers a significant portion of the NTSC color gamut.
