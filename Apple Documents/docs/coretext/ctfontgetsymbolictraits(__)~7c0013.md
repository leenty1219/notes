---
title: "CTFontGetSymbolicTraits(_:)"
path: /documentation/coretext/ctfontgetsymbolictraits(_:)
url: https://developer.apple.com/documentation/coretext/ctfontgetsymbolictraits(_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontGetSymbolicTraits(_:)

*Function*

Returns the symbolic traits of the given font.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontGetSymbolicTraits(_ font: CTFont) -> CTFontSymbolicTraits
```

## Parameters

- `font`: The font reference.

## Return Value

The symbolic traits of the font. This is equivalent to the `kCTFontSymbolicTrait` value of the traits dictionary.

## Discussion

See the Constants section of [`CTFontDescriptor`](ctfontdescriptor.md) for a definition of the font traits.

## See Also

### Getting Font Data

- [`CTFontCopyFontDescriptor(_:)`](ctfontcopyfontdescriptor(__)~12a88d.md) — Returns the normalized font descriptor for the given font reference.
- [`CTFontCopyAttribute(_:_:)`](ctfontcopyattribute(____)~5a9400.md) — Returns the value associated with an arbitrary attribute of the given font.
- [`CTFontGetSize(_:)`](ctfontgetsize(__)~ef744f.md) — Returns the point size of the given font.
- [`CTFontGetMatrix(_:)`](ctfontgetmatrix(__)~e20312.md) — Returns the transformation matrix of the given font.
- [`CTFontCopyTraits(_:)`](ctfontcopytraits(__)~24db30.md) — Returns the traits dictionary of the given font.
- [`CTFontCopyDefaultCascadeListForLanguages(_:_:)`](ctfontcopydefaultcascadelistforlanguages(____)~c64d3a.md) — Retrieves an ordered list of font substitution preferences.
