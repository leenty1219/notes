---
title: "CTFontCopyAttribute(_:_:)"
path: /documentation/coretext/ctfontcopyattribute(_:_:)
url: https://developer.apple.com/documentation/coretext/ctfontcopyattribute(_:_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontCopyAttribute(_:_:)

*Function*

Returns the value associated with an arbitrary attribute of the given font.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontCopyAttribute(_ font: CTFont, _ attribute: CFString) -> CFTypeRef?
```

## Parameters

- `font`: The font reference.
- `attribute`: The requested attribute.

## Return Value

A retained reference to an arbitrary attribute or `NULL` if the requested attribute is not present.

## Discussion

Refer to the attribute definitions documentation for information as to how each attribute is packaged as a `CFType`.

## See Also

### Getting Font Data

- [`CTFontCopyFontDescriptor(_:)`](ctfontcopyfontdescriptor(__)~12a88d.md) — Returns the normalized font descriptor for the given font reference.
- [`CTFontGetSize(_:)`](ctfontgetsize(__)~ef744f.md) — Returns the point size of the given font.
- [`CTFontGetMatrix(_:)`](ctfontgetmatrix(__)~e20312.md) — Returns the transformation matrix of the given font.
- [`CTFontGetSymbolicTraits(_:)`](ctfontgetsymbolictraits(__)~7c0013.md) — Returns the symbolic traits of the given font.
- [`CTFontCopyTraits(_:)`](ctfontcopytraits(__)~24db30.md) — Returns the traits dictionary of the given font.
- [`CTFontCopyDefaultCascadeListForLanguages(_:_:)`](ctfontcopydefaultcascadelistforlanguages(____)~c64d3a.md) — Retrieves an ordered list of font substitution preferences.
