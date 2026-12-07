---
title: "CTFontCopyDefaultCascadeListForLanguages(_:_:)"
path: /documentation/coretext/ctfontcopydefaultcascadelistforlanguages(_:_:)
url: https://developer.apple.com/documentation/coretext/ctfontcopydefaultcascadelistforlanguages(_:_:)
kind: func
module: Core Text
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontCopyDefaultCascadeListForLanguages(_:_:)

*Function*

Retrieves an ordered list of font substitution preferences.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontCopyDefaultCascadeListForLanguages(_ font: CTFont, _ languagePrefList: CFArray?) -> CFArray?
```

## Parameters

- `font`: The font reference.
- `languagePrefList`: The language preference list, an ordered array of [`CFString`](../corefoundation/cfstring.md)s of ISO language codes.

## Return Value

An ordered list of [`CTFontDescriptor`](ctfontdescriptor.md)s for font fallback according to the given language preferences.

## Discussion

When the original `font` used for text layout and rendering does not support a certain Unicode character from the provided text, the system follows this list to pick a fallback font that includes the character.

The font alternatives in the cascade list match the original font’s style, weight, and width.

## See Also

### Getting Font Data

- [`CTFontCopyFontDescriptor(_:)`](ctfontcopyfontdescriptor(__)~12a88d.md) — Returns the normalized font descriptor for the given font reference.
- [`CTFontCopyAttribute(_:_:)`](ctfontcopyattribute(____)~5a9400.md) — Returns the value associated with an arbitrary attribute of the given font.
- [`CTFontGetSize(_:)`](ctfontgetsize(__)~ef744f.md) — Returns the point size of the given font.
- [`CTFontGetMatrix(_:)`](ctfontgetmatrix(__)~e20312.md) — Returns the transformation matrix of the given font.
- [`CTFontGetSymbolicTraits(_:)`](ctfontgetsymbolictraits(__)~7c0013.md) — Returns the symbolic traits of the given font.
- [`CTFontCopyTraits(_:)`](ctfontcopytraits(__)~24db30.md) — Returns the traits dictionary of the given font.
