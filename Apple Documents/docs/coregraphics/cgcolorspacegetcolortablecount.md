---
title: "CGColorSpaceGetColorTableCount"
path: /documentation/coregraphics/cgcolorspacegetcolortablecount
url: https://developer.apple.com/documentation/coregraphics/cgcolorspacegetcolortablecount
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGColorSpaceGetColorTableCount

*Function*

Returns the number of entries in the color table of an indexed color space.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
extern size_t CGColorSpaceGetColorTableCount(CGColorSpaceRef space);
```

## Parameters

- `space`: A color space object for an indexed color space.

## Return Value

The number of entries in the color table of the `space` parameter if the color space is an indexed color space; otherwise, returns `0`.

## See Also

### Examining a Color Space

- [`baseColorSpace`](cgcolorspace/basecolorspace.md) — Returns the base color space of a pattern or indexed color space.
- [`numberOfComponents`](cgcolorspace/numberofcomponents.md) — Returns the number of color components in a color space.
- [`model`](cgcolorspace/model.md) — Returns the color space model of the provided color space.
- [`CGColorSpaceModel`](cgcolorspacemodel.md) — Models for color spaces.
- [`copyICCData()`](cgcolorspace/copyiccdata().md) — Returns a copy of the ICC profile data of the provided color space.
- [`copyPropertyList()`](cgcolorspace/copypropertylist().md) — Returns a copy of the color space’s properties.
- [`iccData`](cgcolorspace/iccdata.md) — Returns a copy of the ICC profile of the provided color space. *(deprecated)*
- [`name`](cgcolorspace/name.md) — Returns the name used to create the specified color space.
- [`supportsOutput`](cgcolorspace/supportsoutput.md) — Returns a Boolean indicating whether the color space can be used as a destination color space.
- [`isWideGamutRGB`](cgcolorspace/iswidegamutrgb.md) — Returns whether the RGB color space covers a significant portion of the NTSC color gamut.
- [`CGColorSpaceGetColorTable`](cgcolorspacegetcolortable.md) — Copies the entries in the color table of an indexed color space.
