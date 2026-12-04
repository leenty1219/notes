---
title: "CTFontCreateWithNameAndOptions(_:_:_:_:)"
path: /documentation/coretext/ctfontcreatewithnameandoptions(_:_:_:_:)
url: https://developer.apple.com/documentation/coretext/ctfontcreatewithnameandoptions(_:_:_:_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontCreateWithNameAndOptions(_:_:_:_:)

*Function*

Returns a new font reference for the given name.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontCreateWithNameAndOptions(_ name: CFString, _ size: CGFloat, _ matrix: UnsafePointer<CGAffineTransform>?, _ options: CTFontOptions) -> CTFont
```

## Parameters

- `name`: The font name for which you wish to create a new font reference. A valid PostScript name is preferred, although other font name types are matched in a fallback manner.
- `size`: The point size for the font reference. If 0.0 is specified, the default font size of 12.0 is used.  This parameter is optional.
- `matrix`: The transformation matrix for the font.  In most cases, set this parameter to be `NULL`.  If `NULL` is specified, the identity matrix is used.  This parameter is optional.
- `options`: Options flags. See [`CTFontOptions`](ctfontoptions.md) for values.  This parameter is optional.

## Return Value

Returns a `CTFontRef` that best matches the name provided with size and matrix attributes.

## Discussion

The `name` parameter is the only required parameter, and default values are used for unspecified parameters (`0.0` for `size` and `NULL` for `matrix` and `options`). If all parameters cannot be matched identically, a best match is found.

## See Also

### Creating Fonts

- [`CTFontCreateWithName(_:_:_:)`](ctfontcreatewithname(______)~ac9c62.md) — Returns a new font reference for the given name.
- [`CTFontCreateWithFontDescriptor(_:_:_:)`](ctfontcreatewithfontdescriptor(______)~272fbc.md) — Returns a new font reference that best matches the given font descriptor.
- [`CTFontCreateWithFontDescriptorAndOptions(_:_:_:_:)`](ctfontcreatewithfontdescriptorandoptions(________)~6816b0.md) — Returns a new font reference that best matches the given font descriptor.
- [`CTFontCreateUIFontForLanguage(_:_:_:)`](ctfontcreateuifontforlanguage(______)~1ce529.md) — Returns the special user-interface font for the given language and user-interface type.
- [`CTFontCreateCopyWithAttributes(_:_:_:_:)`](ctfontcreatecopywithattributes(________)~9aed59.md) — Returns a new font with additional attributes based on the original font.
- [`CTFontCreateCopyWithSymbolicTraits(_:_:_:_:_:)`](ctfontcreatecopywithsymbolictraits(__________)~a6917f.md) — Returns a new font in the same font family as the original with the specified symbolic traits.
- [`CTFontCreateCopyWithFamily(_:_:_:_:)`](ctfontcreatecopywithfamily(________)~afcd09.md) — Returns a new font in the specified family based on the traits of the original font.
- [`CTFontCreateForString(_:_:_:)`](ctfontcreateforstring(______)~b90290.md) — Returns a font reference that most accurately maps the string range based on the current font.
- [`CTFontCreateForStringWithLanguage(_:_:_:_:)`](ctfontcreateforstringwithlanguage(________)~3740bf.md) — Returns a font reference that most accurately maps the string range based on the current font and language.
