---
title: "CTFontCopyFontDescriptor(_:)"
path: /documentation/coretext/ctfontcopyfontdescriptor(_:)
url: https://developer.apple.com/documentation/coretext/ctfontcopyfontdescriptor(_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontCopyFontDescriptor(_:)

*Function*

Returns the normalized font descriptor for the given font reference.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontCopyFontDescriptor(_ font: CTFont) -> CTFontDescriptor
```

## Parameters

- `font`: The font reference.

## Return Value

A normalized font descriptor for a font containing enough information to recreate this font at a later time.

## See Also

### Getting Font Data

- [`CTFontCopyAttribute(_:_:)`](ctfontcopyattribute(____)~5a9400.md) — Returns the value associated with an arbitrary attribute of the given font.
- [`CTFontGetSize(_:)`](ctfontgetsize(__)~ef744f.md) — Returns the point size of the given font.
- [`CTFontGetMatrix(_:)`](ctfontgetmatrix(__)~e20312.md) — Returns the transformation matrix of the given font.
- [`CTFontGetSymbolicTraits(_:)`](ctfontgetsymbolictraits(__)~7c0013.md) — Returns the symbolic traits of the given font.
- [`CTFontCopyTraits(_:)`](ctfontcopytraits(__)~24db30.md) — Returns the traits dictionary of the given font.
- [`CTFontCopyDefaultCascadeListForLanguages(_:_:)`](ctfontcopydefaultcascadelistforlanguages(____)~c64d3a.md) — Retrieves an ordered list of font substitution preferences.
