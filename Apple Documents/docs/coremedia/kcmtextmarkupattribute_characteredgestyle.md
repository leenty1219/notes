---
title: "kCMTextMarkupAttribute_CharacterEdgeStyle"
path: /documentation/coremedia/kcmtextmarkupattribute_characteredgestyle
url: https://developer.apple.com/documentation/coremedia/kcmtextmarkupattribute_characteredgestyle
kind: var
module: Core Media
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# kCMTextMarkupAttribute_CharacterEdgeStyle

*Global Variable*

A style for character edges.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
let kCMTextMarkupAttribute_CharacterEdgeStyle: CFString
```

## Discussion

This attribute’s value must be one of the constants listed below that control the shape of the edges of drawn characters. The default value is [`kCMTextMarkupCharacterEdgeStyle_None`](kcmtextmarkupcharacteredgestyle_none.md).

## Topics

### Edge Styles

- [`kCMTextMarkupCharacterEdgeStyle_None`](kcmtextmarkupcharacteredgestyle_none.md) — No edge style.
- [`kCMTextMarkupCharacterEdgeStyle_Raised`](kcmtextmarkupcharacteredgestyle_raised.md) — A raised edge style.
- [`kCMTextMarkupCharacterEdgeStyle_Depressed`](kcmtextmarkupcharacteredgestyle_depressed.md) — A depressed edge style.
- [`kCMTextMarkupCharacterEdgeStyle_Uniform`](kcmtextmarkupcharacteredgestyle_uniform.md) — A uniform border style.
- [`kCMTextMarkupCharacterEdgeStyle_DropShadow`](kcmtextmarkupcharacteredgestyle_dropshadow.md) — A drop shadow style.

## See Also

### Styles

- [`kCMTextMarkupAttribute_BoldStyle`](kcmtextmarkupattribute_boldstyle.md) — A bold font style.
- [`kCMTextMarkupAttribute_ItalicStyle`](kcmtextmarkupattribute_italicstyle.md) — An italic font style.
- [`kCMTextMarkupAttribute_UnderlineStyle`](kcmtextmarkupattribute_underlinestyle.md) — An underline font style.
