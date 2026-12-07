---
title: "CGColorSpaceGetColorTable"
path: /documentation/coregraphics/cgcolorspacegetcolortable
url: https://developer.apple.com/documentation/coregraphics/cgcolorspacegetcolortable
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGColorSpaceGetColorTable

*Function*

Copies the entries in the color table of an indexed color space.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
extern void CGColorSpaceGetColorTable(CGColorSpaceRef space, uint8_t *table);
```

## Parameters

- `space`: A color space object for an indexed color space.
- `table`: The array pointed to by table should be at least as large as the number of entries in the color table. On output, the array contains the table data  in the same format as that passed to [`init(indexedBaseSpace:last:colorTable:)`](cgcolorspace/init(indexedbasespace_last_colortable_)~de1f1f.md).

## Discussion

This function does nothing if the color space is not an indexed color space. To determine whether a color space is an indexed color space, call the function [`model`](cgcolorspace/model.md).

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
- [`CGColorSpaceGetColorTableCount`](cgcolorspacegetcolortablecount.md) — Returns the number of entries in the color table of an indexed color space.
