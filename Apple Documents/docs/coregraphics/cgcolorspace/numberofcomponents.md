---
title: "numberOfComponents"
path: /documentation/coregraphics/cgcolorspace/numberofcomponents
url: https://developer.apple.com/documentation/coregraphics/cgcolorspace/numberofcomponents
kind: property
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# numberOfComponents

*Instance Property*

Returns the number of color components in a color space.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var numberOfComponents: Int { get }
```

## Discussion

A color space defines an n-dimensional space whose dimensions (or components) represent intensity values. Use this function to obtain the number of components in a given color space: for example, in an RGB color space this function returns 3 (for the three intensity values red, green, and blue).

## See Also

### Examining a Color Space

- [`baseColorSpace`](basecolorspace.md) — Returns the base color space of a pattern or indexed color space.
- [`model`](model.md) — Returns the color space model of the provided color space.
- [`CGColorSpaceModel`](../cgcolorspacemodel.md) — Models for color spaces.
- [`colorTable`](colortable.md) — The entries in the color table of an indexed color space.
- [`copyICCData()`](copyiccdata().md) — Returns a copy of the ICC profile data of the provided color space.
- [`copyPropertyList()`](copypropertylist().md) — Returns a copy of the color space’s properties.
- [`iccData`](iccdata.md) — Returns a copy of the ICC profile of the provided color space. *(deprecated)*
- [`name`](name.md) — Returns the name used to create the specified color space.
- [`supportsOutput`](supportsoutput.md) — Returns a Boolean indicating whether the color space can be used as a destination color space.
- [`isWideGamutRGB`](iswidegamutrgb.md) — Returns whether the RGB color space covers a significant portion of the NTSC color gamut.
