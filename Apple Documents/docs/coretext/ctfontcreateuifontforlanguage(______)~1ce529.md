---
title: "CTFontCreateUIFontForLanguage(_:_:_:)"
path: /documentation/coretext/ctfontcreateuifontforlanguage(_:_:_:)
url: https://developer.apple.com/documentation/coretext/ctfontcreateuifontforlanguage(_:_:_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontCreateUIFontForLanguage(_:_:_:)

*Function*

Returns the special user-interface font for the given language and user-interface type.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontCreateUIFontForLanguage(_ uiType: CTFontUIFontType, _ size: CGFloat, _ language: CFString?) -> CTFont?
```

## Parameters

- `uiType`: A  constant specifying the intended user-interface use for the requested font reference. See Enumerations for possible values.
- `size`: The point size for the font reference. If `0.0` is specified, the default size for the requested user-interface type is used.
- `language`: Language specifier string to select a font for a particular localization. If `NULL` is specified, the current system language is used. The format of the language identifier should conform to the RFC 3066bis standard.

## Return Value

The correct font for various user-interface uses.

## Discussion

The only required parameter is the `uiType` selector; the other parameters have default values.

## See Also

### Creating Fonts

- [`CTFontCreateWithName(_:_:_:)`](ctfontcreatewithname(______)~ac9c62.md) — Returns a new font reference for the given name.
- [`CTFontCreateWithNameAndOptions(_:_:_:_:)`](ctfontcreatewithnameandoptions(________)~6938b8.md) — Returns a new font reference for the given name.
- [`CTFontCreateWithFontDescriptor(_:_:_:)`](ctfontcreatewithfontdescriptor(______)~272fbc.md) — Returns a new font reference that best matches the given font descriptor.
- [`CTFontCreateWithFontDescriptorAndOptions(_:_:_:_:)`](ctfontcreatewithfontdescriptorandoptions(________)~6816b0.md) — Returns a new font reference that best matches the given font descriptor.
- [`CTFontCreateCopyWithAttributes(_:_:_:_:)`](ctfontcreatecopywithattributes(________)~9aed59.md) — Returns a new font with additional attributes based on the original font.
- [`CTFontCreateCopyWithSymbolicTraits(_:_:_:_:_:)`](ctfontcreatecopywithsymbolictraits(__________)~a6917f.md) — Returns a new font in the same font family as the original with the specified symbolic traits.
- [`CTFontCreateCopyWithFamily(_:_:_:_:)`](ctfontcreatecopywithfamily(________)~afcd09.md) — Returns a new font in the specified family based on the traits of the original font.
- [`CTFontCreateForString(_:_:_:)`](ctfontcreateforstring(______)~b90290.md) — Returns a font reference that most accurately maps the string range based on the current font.
- [`CTFontCreateForStringWithLanguage(_:_:_:_:)`](ctfontcreateforstringwithlanguage(________)~3740bf.md) — Returns a font reference that most accurately maps the string range based on the current font and language.
