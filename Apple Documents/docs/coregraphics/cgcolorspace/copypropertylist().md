---
title: "copyPropertyList()"
path: /documentation/coregraphics/cgcolorspace/copypropertylist()
url: https://developer.apple.com/documentation/coregraphics/cgcolorspace/copypropertylist()
kind: method
module: Core Graphics
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# copyPropertyList()

*Instance Method*

Returns a copy of the color space’s properties.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
func copyPropertyList() -> CFPropertyList?
```

## See Also

### Related Documentation

- [`init(propertyListPlist:)`](init(propertylistplist_)~a68da4.md) — Creates a color space from a property list.

### Examining a Color Space

- [`baseColorSpace`](basecolorspace.md) — Returns the base color space of a pattern or indexed color space.
- [`numberOfComponents`](numberofcomponents.md) — Returns the number of color components in a color space.
- [`model`](model.md) — Returns the color space model of the provided color space.
- [`CGColorSpaceModel`](../cgcolorspacemodel.md) — Models for color spaces.
- [`colorTable`](colortable.md) — The entries in the color table of an indexed color space.
- [`copyICCData()`](copyiccdata().md) — Returns a copy of the ICC profile data of the provided color space.
- [`iccData`](iccdata.md) — Returns a copy of the ICC profile of the provided color space. *(deprecated)*
- [`name`](name.md) — Returns the name used to create the specified color space.
- [`supportsOutput`](supportsoutput.md) — Returns a Boolean indicating whether the color space can be used as a destination color space.
- [`isWideGamutRGB`](iswidegamutrgb.md) — Returns whether the RGB color space covers a significant portion of the NTSC color gamut.
