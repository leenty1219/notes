---
title: "CGFont"
path: /documentation/coregraphics/cgfont
url: https://developer.apple.com/documentation/coregraphics/cgfont
kind: class
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGFont

*Class*

A set of character glyphs and layout information for drawing text.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CGFont
```

## Overview

A glyph can represent a single character (such as ‘b’), more than one character (such as the “ﬁ” ligature), or a special character such as a space. Core Graphics retrieves the glyphs for the font from ATS (Apple Type Services) and paints the glyphs based on the relevant parameters of the current graphics state.

Core Graphics provides a limited, low-level interface for drawing text. For information on text-drawing functions, see [`CGContext`](cgcontext.md). For full Unicode and text-layout support,  use the services provided by TextKit).

## Topics

### Creating Font Objects

- [`init(_:)`](cgfont/init(__)-9aour~71ddd8.md) — Creates a font object from data supplied from a data provider.
- [`init(_:)`](cgfont/init(__)-1p4b~b1fcd1.md) — Creates a font object corresponding to the font specified by a PostScript or full name.

### Examining Font Metadata

- [`fullName`](cgfont/fullname.md) — Returns the full name associated with a font object.

### Examining Font Metrics

- [`ascent`](cgfont/ascent.md) — Returns the ascent of a font.
- [`capHeight`](cgfont/capheight.md) — Returns the cap height of a font.
- [`descent`](cgfont/descent.md) — Returns the descent of a font.
- [`fontBBox`](cgfont/fontbbox.md) — Returns the bounding box of a font.
- [`italicAngle`](cgfont/italicangle.md) — Returns the italic angle of a font.
- [`leading`](cgfont/leading.md) — Returns the leading of a font.
- [`stemV`](cgfont/stemv.md) — Returns the thickness of the dominant vertical stems of glyphs in a font.
- [`unitsPerEm`](cgfont/unitsperem.md) — Returns the number of glyph space units per em for the provided font.
- [`xHeight`](cgfont/xheight.md) — Returns the x-height of a font.

### Working with PostScript Fonts

- [`postScriptName`](cgfont/postscriptname.md) — Obtains the PostScript name of a font.
- [`canCreatePostScriptSubset(_:)`](cgfont/cancreatepostscriptsubset(__)~4078a7.md) — Determines whether Core Graphics can create a subset of the font in PostScript format.
- [`createPostScriptSubset(subsetName:format:glyphs:count:encoding:)`](cgfont/createpostscriptsubset(subsetname_format_glyphs_count_encoding_)~b49d16.md) — Creates a subset of the font in the specified PostScript format.
- [`CGFontPostScriptFormat`](cgfontpostscriptformat.md) — Possible formats for a PostScript font subset.
- [`createPostScriptEncoding(encoding:)`](cgfont/createpostscriptencoding(encoding_)~1777a7.md) — Creates a PostScript encoding of a font.

### Working with Font Tables

- [`tableTags`](cgfont/tabletags.md) — Returns an array of tags that correspond to the font tables for a font.
- [`table(for:)`](cgfont/table(for_)~dad261.md) — Returns the font table that corresponds to the provided tag.
- [Font Table Index Values](font-table-index-values.md) — Possible values for an index into a font table.
- [Obsolete Font Table Index Values](obsolete-font-table-index-values.md) — Deprecated values for an index into a font table.

### Working with Variations

- [`copy(withVariations:)`](cgfont/copy(withvariations_)~c9182c.md) — Creates a copy of a font using a variation specification dictionary.
- [`variations`](cgfont/variations.md) — Returns the variation specification dictionary for a font.
- [`variationAxes`](cgfont/variationaxes.md) — Returns an array of the variation axis dictionaries for a font.
- [Font Variation Axis Keys](font-variation-axis-keys.md) — Keys used for a font variation axis dictionary.

### Working with Glyphs

- [`numberOfGlyphs`](cgfont/numberofglyphs.md) — Returns the number of glyphs in a font.
- [`name(for:)`](cgfont/name(for_)~286ef6.md) — Returns the glyph name of the specified glyph in the specified font.
- [`getGlyphWithGlyphName(name:)`](cgfont/getglyphwithglyphname(name_)~892a41.md) — Returns the glyph for the glyph name associated with the specified font object.
- [`getGlyphBBoxes(glyphs:count:bboxes:)`](cgfont/getglyphbboxes(glyphs_count_bboxes_)~ae95d4.md) — Get the bounding box of each glyph in an array.
- [`getGlyphAdvances(glyphs:count:advances:)`](cgfont/getglyphadvances(glyphs_count_advances_)~c437d6.md) — Gets the advance width of each glyph in the provided array.
- [`CGGlyph`](cgglyph.md) — An index into the internal glyph table of a font.
- [`kCGGlyphMax`](kcgglyphmax.md) — The maximum allowed value of a [`CGGlyph`](cgglyph.md).
- [`CGFontIndex`](cgfontindex.md) — An index into a font table.
- [`kCGFontIndexMax`](kcgfontindexmax.md) — The maximum allowed value of a [`CGFontIndex`](cgfontindex.md).
- [`kCGFontIndexInvalid`](kcgfontindexinvalid.md) — An invalid font index (a value which never represents a valid glyph).

### Working with Core Foundation Types

- [`typeID`](cgfont/typeid.md) — Returns the Core Foundation type identifier for Core Graphics fonts.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Related Documentation

- [Quartz 2D Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/drawingwithquartz2d/Introduction/Introduction.html#//apple_ref/doc/uid/TP30001066)

### Colors and Fonts

- [`CGColor`](cgcolor.md) — A set of components that define a color, with a color space specifying how to interpret them.
- [`CGColorConversionInfo`](cgcolorconversioninfo.md) — An object that describes how to convert between color spaces for use by other system services.
- [`CGColorSpace`](cgcolorspace.md) — A profile that specifies how to interpret a color value for display.
