---
title: "CTFontCreateForString(_:_:_:)"
path: /documentation/coretext/ctfontcreateforstring(_:_:_:)
url: https://developer.apple.com/documentation/coretext/ctfontcreateforstring(_:_:_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontCreateForString(_:_:_:)

*Function*

Returns a font reference that most accurately maps the string range based on the current font.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontCreateForString(_ currentFont: CTFont, _ string: CFString, _ range: CFRange) -> CTFont
```

## Parameters

- `currentFont`: The current font that contains a valid cascade list.
- `string`: A Unicode string containing characters that can’t be encoded by the current font.
- `range`: A [`CFRange`](../corefoundation/cfrange.md) structure specifying the range of the string to map.

## Return Value

The best substitute font from the cascade list of the current font that can encode the specified string range.

## Discussion

If the current font can encode the string range, the function retains and returns the font.

## See Also

### Related Documentation

- [`CTFontCopyCharacterSet(_:)`](ctfontcopycharacterset(__)~5907c1.md) — Returns the Unicode character set of the font.
- [`CTFontGetGlyphsForCharacters(_:_:_:_:)`](ctfontgetglyphsforcharacters(________)~f3c262.md) — Performs basic character-to-glyph mapping.
- [`kCTFontCascadeListAttribute`](kctfontcascadelistattribute.md) — The cascade list used for a font reference.

### Creating Fonts

- [`CTFontCreateWithName(_:_:_:)`](ctfontcreatewithname(______)~ac9c62.md) — Returns a new font reference for the given name.
- [`CTFontCreateWithNameAndOptions(_:_:_:_:)`](ctfontcreatewithnameandoptions(________)~6938b8.md) — Returns a new font reference for the given name.
- [`CTFontCreateWithFontDescriptor(_:_:_:)`](ctfontcreatewithfontdescriptor(______)~272fbc.md) — Returns a new font reference that best matches the given font descriptor.
- [`CTFontCreateWithFontDescriptorAndOptions(_:_:_:_:)`](ctfontcreatewithfontdescriptorandoptions(________)~6816b0.md) — Returns a new font reference that best matches the given font descriptor.
- [`CTFontCreateUIFontForLanguage(_:_:_:)`](ctfontcreateuifontforlanguage(______)~1ce529.md) — Returns the special user-interface font for the given language and user-interface type.
- [`CTFontCreateCopyWithAttributes(_:_:_:_:)`](ctfontcreatecopywithattributes(________)~9aed59.md) — Returns a new font with additional attributes based on the original font.
- [`CTFontCreateCopyWithSymbolicTraits(_:_:_:_:_:)`](ctfontcreatecopywithsymbolictraits(__________)~a6917f.md) — Returns a new font in the same font family as the original with the specified symbolic traits.
- [`CTFontCreateCopyWithFamily(_:_:_:_:)`](ctfontcreatecopywithfamily(________)~afcd09.md) — Returns a new font in the specified family based on the traits of the original font.
- [`CTFontCreateForStringWithLanguage(_:_:_:_:)`](ctfontcreateforstringwithlanguage(________)~3740bf.md) — Returns a font reference that most accurately maps the string range based on the current font and language.
