---
title: "CTFont"
path: /documentation/coretext/ctfont
url: https://developer.apple.com/documentation/coretext/ctfont
kind: class
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTFont

*Class*

A font object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CTFont
```

## Overview

The `CTFont` opaque type represents a Core Text font object.

Font objects represent fonts to an application, providing access to characteristics of the font, such as point size, transform matrix, and other attributes. Fonts provide assistance in laying out glyphs relative to one another and are used to establish the current font when drawing in a graphics context.

## Topics

### Creating Fonts

- [`CTFontCreateWithName(_:_:_:)`](ctfontcreatewithname(______)~ac9c62.md) — Returns a new font reference for the given name.
- [`CTFontCreateWithNameAndOptions(_:_:_:_:)`](ctfontcreatewithnameandoptions(________)~6938b8.md) — Returns a new font reference for the given name.
- [`CTFontCreateWithFontDescriptor(_:_:_:)`](ctfontcreatewithfontdescriptor(______)~272fbc.md) — Returns a new font reference that best matches the given font descriptor.
- [`CTFontCreateWithFontDescriptorAndOptions(_:_:_:_:)`](ctfontcreatewithfontdescriptorandoptions(________)~6816b0.md) — Returns a new font reference that best matches the given font descriptor.
- [`CTFontCreateUIFontForLanguage(_:_:_:)`](ctfontcreateuifontforlanguage(______)~1ce529.md) — Returns the special user-interface font for the given language and user-interface type.
- [`CTFontCreateCopyWithAttributes(_:_:_:_:)`](ctfontcreatecopywithattributes(________)~9aed59.md) — Returns a new font with additional attributes based on the original font.
- [`CTFontCreateCopyWithSymbolicTraits(_:_:_:_:_:)`](ctfontcreatecopywithsymbolictraits(__________)~a6917f.md) — Returns a new font in the same font family as the original with the specified symbolic traits.
- [`CTFontCreateCopyWithFamily(_:_:_:_:)`](ctfontcreatecopywithfamily(________)~afcd09.md) — Returns a new font in the specified family based on the traits of the original font.
- [`CTFontCreateForString(_:_:_:)`](ctfontcreateforstring(______)~b90290.md) — Returns a font reference that most accurately maps the string range based on the current font.
- [`CTFontCreateForStringWithLanguage(_:_:_:_:)`](ctfontcreateforstringwithlanguage(________)~3740bf.md) — Returns a font reference that most accurately maps the string range based on the current font and language.

### Getting Font Data

- [`CTFontCopyFontDescriptor(_:)`](ctfontcopyfontdescriptor(__)~12a88d.md) — Returns the normalized font descriptor for the given font reference.
- [`CTFontCopyAttribute(_:_:)`](ctfontcopyattribute(____)~5a9400.md) — Returns the value associated with an arbitrary attribute of the given font.
- [`CTFontGetSize(_:)`](ctfontgetsize(__)~ef744f.md) — Returns the point size of the given font.
- [`CTFontGetMatrix(_:)`](ctfontgetmatrix(__)~e20312.md) — Returns the transformation matrix of the given font.
- [`CTFontGetSymbolicTraits(_:)`](ctfontgetsymbolictraits(__)~7c0013.md) — Returns the symbolic traits of the given font.
- [`CTFontCopyTraits(_:)`](ctfontcopytraits(__)~24db30.md) — Returns the traits dictionary of the given font.
- [`CTFontCopyDefaultCascadeListForLanguages(_:_:)`](ctfontcopydefaultcascadelistforlanguages(____)~c64d3a.md) — Retrieves an ordered list of font substitution preferences.

### Getting Font Names

- [`CTFontCopyPostScriptName(_:)`](ctfontcopypostscriptname(__)~cb14e2.md) — Returns the PostScript name of the given font.
- [`CTFontCopyFamilyName(_:)`](ctfontcopyfamilyname(__)~14f448.md) — Returns the family name of the given font.
- [`CTFontCopyFullName(_:)`](ctfontcopyfullname(__)~09d615.md) — Returns the full name of the given font.
- [`CTFontCopyDisplayName(_:)`](ctfontcopydisplayname(__)~b5c5c9.md) — Returns the display name of the given font.
- [`CTFontCopyName(_:_:)`](ctfontcopyname(____)~d97ae3.md) — Returns a reference to the requested name of the given font.
- [`CTFontCopyLocalizedName(_:_:_:)`](ctfontcopylocalizedname(______)~bc47cd.md) — Returns a reference to a localized name for the given font.

### Working With Encoding

- [`CTFontCopyCharacterSet(_:)`](ctfontcopycharacterset(__)~5907c1.md) — Returns the Unicode character set of the font.
- [`CTFontGetStringEncoding(_:)`](ctfontgetstringencoding(__)~958b97.md) — Returns the best string encoding for legacy format support.
- [`CTFontCopySupportedLanguages(_:)`](ctfontcopysupportedlanguages(__)~8e2bc2.md) — Returns an array of languages supported by the font.

### Getting Font Metrics

- [`CTFontGetAscent(_:)`](ctfontgetascent(__)~04588d.md) — Returns the scaled font-ascent metric of the given font.
- [`CTFontGetDescent(_:)`](ctfontgetdescent(__)~bd22f3.md) — Returns the scaled font-descent metric of the given font.
- [`CTFontGetLeading(_:)`](ctfontgetleading(__)~23f04e.md) — Returns the scaled font-leading metric of the given font.
- [`CTFontGetUnitsPerEm(_:)`](ctfontgetunitsperem(__)~16c71c.md) — Returns the units-per-em metric of the given font.
- [`CTFontGetGlyphCount(_:)`](ctfontgetglyphcount(__)~75f646.md) — Returns the number of glyphs of the given font.
- [`CTFontGetBoundingBox(_:)`](ctfontgetboundingbox(__)~cf7136.md) — Returns the scaled bounding box of the given font.
- [`CTFontGetUnderlinePosition(_:)`](ctfontgetunderlineposition(__)~f300ff.md) — Returns the scaled underline position of the given font.
- [`CTFontGetUnderlineThickness(_:)`](ctfontgetunderlinethickness(__)~a0feca.md) — Returns the scaled underline-thickness metric of the given font.
- [`CTFontGetSlantAngle(_:)`](ctfontgetslantangle(__)~25fd17.md) — Returns the slant angle of the given font.
- [`CTFontGetCapHeight(_:)`](ctfontgetcapheight(__)~62519f.md) — Returns the cap-height metric of the given font.
- [`CTFontGetXHeight(_:)`](ctfontgetxheight(__)~23cece.md) — Returns the x-height metric of the given font.

### Getting Glyph Data

- [`CTFontCreatePathForGlyph(_:_:_:)`](ctfontcreatepathforglyph(______)~0f45ec.md) — Creates a path for the specified glyph.
- [`CTFontGetGlyphWithName(_:_:)`](ctfontgetglyphwithname(____)~6f3c66.md) — Returns the glyph for the specified name.
- [`CTFontGetBoundingRectsForGlyphs(_:_:_:_:_:)`](ctfontgetboundingrectsforglyphs(__________)~498578.md) — Calculates the bounding rects for an array of glyphs and returns the overall bounding rectangle for the glyph run.
- [`CTFontGetAdvancesForGlyphs(_:_:_:_:_:)`](ctfontgetadvancesforglyphs(__________)~15c4ef.md) — Calculates the advances for an array of glyphs and returns the summed advance.
- [`CTFontGetOpticalBoundsForGlyphs(_:_:_:_:_:)`](ctfontgetopticalboundsforglyphs(__________)~2ac5b7.md) — Calculates the optical bounds for an array of glyphs and returns the overall optical bounds for the run.
- [`CTFontGetVerticalTranslationsForGlyphs(_:_:_:_:)`](ctfontgetverticaltranslationsforglyphs(________)~7d7bf1.md) — Calculates the offset from the default (horizontal) origin to the vertical origin for an array of glyphs.

### Working With Font Variations

- [`CTFontCopyVariationAxes(_:)`](ctfontcopyvariationaxes(__)~ad0270.md) — Returns an array of variation axes.
- [`CTFontCopyVariation(_:)`](ctfontcopyvariation(__)~da4a66.md) — Returns a variation dictionary from the font reference.

### Getting Font Features

- [`CTFontCopyFeatures(_:)`](ctfontcopyfeatures(__)~fd8aa5.md) — Returns an array of font features.
- [`CTFontCopyFeatureSettings(_:)`](ctfontcopyfeaturesettings(__)~6c30ed.md) — Returns an array of font feature-setting tuples.

### Working with Glyphs

- [`CTFontGetGlyphsForCharacters(_:_:_:_:)`](ctfontgetglyphsforcharacters(________)~f3c262.md) — Performs basic character-to-glyph mapping.
- [`CTFontDrawGlyphs(_:_:_:_:_:)`](ctfontdrawglyphs(__________)~930adf.md) — Renders the given glyphs of a font at the specified positions in the supplied graphics context.
- [`CTFontGetLigatureCaretPositions(_:_:_:_:)`](ctfontgetligaturecaretpositions(________)~06b08c.md) — Returns caret positions within a glyph.

### Converting Fonts

- [`CTFontCopyGraphicsFont(_:_:)`](ctfontcopygraphicsfont(____)~883439.md) — Returns a Core Graphics font reference and attributes.
- [`CTFontCreateWithGraphicsFont(_:_:_:_:)`](ctfontcreatewithgraphicsfont(________)~3eb56e.md) — Creates a new font reference from an existing Core Graphics font reference.
- [`CTFontGetPlatformFont(_:_:)`](ctfontgetplatformfont(____)~cb0ca3.md) — Returns an ATS font reference and attributes. *(deprecated)*
- [`CTFontCreateWithPlatformFont(_:_:_:_:)`](ctfontcreatewithplatformfont(________)~e66fd5.md) — Creates a new font reference from an ATS font reference. *(deprecated)*
- [`CTFontCreateWithQuickdrawInstance(_:_:_:_:)`](ctfontcreatewithquickdrawinstance(________)~536560.md) — Returns a font reference for the given QuickDraw instance. *(deprecated)*

### Getting Font Table Data

- [`CTFontCopyAvailableTables(_:_:)`](ctfontcopyavailabletables(____)~012542.md) — Returns an array of font table tags.
- [`CTFontCopyTable(_:_:_:)`](ctfontcopytable(______)~71bfcc.md) — Returns a reference to the font table data.

### Getting the Type Identifier

- [`CTFontGetTypeID()`](ctfontgettypeid().md) — Returns the type identifier for Core Text font references.

### Global Variables

- [Name Specifier Constants](name-specifier-constants.md) — Name specifier constants provide access to the different names associated with a font.
- [Font Variation Axis Dictionary Keys](font-variation-axis-dictionary-keys.md) — These constants provide keys to font variation axis dictionary values.
- [Font Feature Constants](font-feature-constants.md) — These constants provide keys to font feature dictionary values.

### Enumerations

- [`CTFontUIFontType`](ctfontuifonttype.md) — Constants that represent the specific user-interface purpose to specify for font creation.
- [`CTFontTableTag`](ctfonttabletag.md) — Font table tags provide access to font table data.
- [`CTFontTableOptions`](ctfonttableoptions.md) — Constants that describe font table options.
- [`CTFontOptions`](ctfontoptions.md) — Options for font creation and descriptor matching.

### Initializers

- [`init(_:size:)`](ctfont/init(__size_)-3do9m~e3c3c1.md)
- [`init(_:size:)`](ctfont/init(__size_)-6lcja~f9956e.md)
- [`init(_:size:)`](ctfont/init(__size_)-8bj7b~f288aa.md)
- [`init(_:size:language:)`](ctfont/init(__size_language_)~c5f190.md)
- [`init(_:transform:)`](ctfont/init(__transform_)-3sscp~34c389.md)
- [`init(_:transform:)`](ctfont/init(__transform_)-a23v~d9db69.md)
- [`init(font:string:range:)`](ctfont/init(font_string_range_)~b4012b.md)
- [`init(font:string:range:language:)`](ctfont/init(font_string_range_language_)~b773f7.md)

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Opaque Types

- [`CTFontCollection`](ctfontcollection.md) — A font collection.
- [`CTFontDescriptor`](ctfontdescriptor.md) — A font descriptor.
- [`CTFrame`](ctframe.md) — A frame.
- [`CTFramesetter`](ctframesetter.md) — Generate text frames.
- [`CTGlyphInfo`](ctglyphinfo.md) — Override a font’s specified mapping from Unicode to the glyph ID.
- [`CTLine`](ctline.md) — A line of text.
- [`CTParagraphStyle`](ctparagraphstyle.md) — Paragraph or ruler attributes in an attributed string.
- [`CTRun`](ctrun.md) — A glyph run.
- [`CTRunDelegate`](ctrundelegate.md) — A run delegate.
- [`CTTextTab`](cttexttab.md) — A tab in a paragraph style, storing an alignment type and location.
- [`CTTypesetter`](cttypesetter.md) — A typesetter which performs line layout.
