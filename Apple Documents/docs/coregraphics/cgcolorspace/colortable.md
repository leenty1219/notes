---
title: "colorTable"
path: /documentation/coregraphics/cgcolorspace/colortable
url: https://developer.apple.com/documentation/coregraphics/cgcolorspace/colortable
kind: property
module: Core Graphics
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 7.0+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# colorTable

*Instance Property*

The entries in the color table of an indexed color space.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 7.0+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var colorTable: [UInt8]? { get }
```

## Discussion

If the color space is an indexed color space, this array contains color component values for the colors in the color space, in the same format you use when creating an indexed color space with the [`init(indexedBaseSpace:last:colorTable:)`](init(indexedbasespace_last_colortable_)~de1f1f.md) initializer.

If the color space is not an indexed color space, this property’s value is `nil`. To determine whether a color space is an indexed color space, read the [`model`](model.md) property.

## See Also

### Examining a Color Space

- [`baseColorSpace`](basecolorspace.md) — Returns the base color space of a pattern or indexed color space.
- [`numberOfComponents`](numberofcomponents.md) — Returns the number of color components in a color space.
- [`model`](model.md) — Returns the color space model of the provided color space.
- [`CGColorSpaceModel`](../cgcolorspacemodel.md) — Models for color spaces.
- [`copyICCData()`](copyiccdata().md) — Returns a copy of the ICC profile data of the provided color space.
- [`copyPropertyList()`](copypropertylist().md) — Returns a copy of the color space’s properties.
- [`iccData`](iccdata.md) — Returns a copy of the ICC profile of the provided color space. *(deprecated)*
- [`name`](name.md) — Returns the name used to create the specified color space.
- [`supportsOutput`](supportsoutput.md) — Returns a Boolean indicating whether the color space can be used as a destination color space.
- [`isWideGamutRGB`](iswidegamutrgb.md) — Returns whether the RGB color space covers a significant portion of the NTSC color gamut.
