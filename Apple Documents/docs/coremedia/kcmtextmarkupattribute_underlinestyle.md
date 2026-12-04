---
title: "kCMTextMarkupAttribute_UnderlineStyle"
path: /documentation/coremedia/kcmtextmarkupattribute_underlinestyle
url: https://developer.apple.com/documentation/coremedia/kcmtextmarkupattribute_underlinestyle
kind: var
module: Core Media
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# kCMTextMarkupAttribute_UnderlineStyle

*Global Variable*

An underline font style.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
let kCMTextMarkupAttribute_UnderlineStyle: CFString
```

## Discussion

This attribute’s value must be a `CFBoolean`. The default is `kCFBooleanFalse`. If this attribute is `kCFBooleanTrue`, the system renders the text with an underline style in addition to other styles you use.

## See Also

### Styles

- [`kCMTextMarkupAttribute_BoldStyle`](kcmtextmarkupattribute_boldstyle.md) — A bold font style.
- [`kCMTextMarkupAttribute_ItalicStyle`](kcmtextmarkupattribute_italicstyle.md) — An italic font style.
- [`kCMTextMarkupAttribute_CharacterEdgeStyle`](kcmtextmarkupattribute_characteredgestyle.md) — A style for character edges.
