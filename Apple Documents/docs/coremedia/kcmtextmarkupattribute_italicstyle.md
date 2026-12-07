---
title: "kCMTextMarkupAttribute_ItalicStyle"
path: /documentation/coremedia/kcmtextmarkupattribute_italicstyle
url: https://developer.apple.com/documentation/coremedia/kcmtextmarkupattribute_italicstyle
kind: var
module: Core Media
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# kCMTextMarkupAttribute_ItalicStyle

*Global Variable*

An italic font style.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
let kCMTextMarkupAttribute_ItalicStyle: CFString
```

## Discussion

This attribute’s value must be a `CFBoolean`. The default is `kCFBooleanFalse`. If this attribute is `kCFBooleanTrue`, the system renders the text with an italic style in addition to other styles you use.

## See Also

### Styles

- [`kCMTextMarkupAttribute_BoldStyle`](kcmtextmarkupattribute_boldstyle.md) — A bold font style.
- [`kCMTextMarkupAttribute_UnderlineStyle`](kcmtextmarkupattribute_underlinestyle.md) — An underline font style.
- [`kCMTextMarkupAttribute_CharacterEdgeStyle`](kcmtextmarkupattribute_characteredgestyle.md) — A style for character edges.
