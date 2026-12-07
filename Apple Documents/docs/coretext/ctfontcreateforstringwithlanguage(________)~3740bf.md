---
title: "CTFontCreateForStringWithLanguage(_:_:_:_:)"
path: /documentation/coretext/ctfontcreateforstringwithlanguage(_:_:_:_:)
url: https://developer.apple.com/documentation/coretext/ctfontcreateforstringwithlanguage(_:_:_:_:)
kind: func
module: Core Text
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontCreateForStringWithLanguage(_:_:_:_:)

*Function*

Returns a font reference that most accurately maps the string range based on the current font and language.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontCreateForStringWithLanguage(_ currentFont: CTFont, _ string: CFString, _ range: CFRange, _ language: CFString?) -> CTFont
```

## Parameters

- `currentFont`: The current font that contains a valid cascade list.
- `string`: A Unicode string containing characters that can’t be encoded by the current font.
- `range`: A [`CFRange`](../corefoundation/cfrange.md) specifying the range of the string to map.
- `language`: A language identifier to select a font for a particular localization.

## Return Value

The best substitute font that can encode the specified string range.

## Discussion

The current font itself can be returned if it covers the string provided. If the caller does not specify the language parameter, the function uses the current system language. The format of the language identifier should conform to [UTS #35](http://unicode.org/reports/tr35/).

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
- [`CTFontCreateForString(_:_:_:)`](ctfontcreateforstring(______)~b90290.md) — Returns a font reference that most accurately maps the string range based on the current font.
