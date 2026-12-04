---
title: "postScriptName"
path: /documentation/coregraphics/cgfont/postscriptname
url: https://developer.apple.com/documentation/coregraphics/cgfont/postscriptname
kind: property
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# postScriptName

*Instance Property*

Obtains the PostScript name of a font.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var postScriptName: CFString? { get }
```

## Discussion

For more information on PostScript format, see *Adobe Type 1 Font Format*, which is available from [http://partners.adobe.com/](http://partners.adobe.com/).

## See Also

### Working with PostScript Fonts

- [`canCreatePostScriptSubset(_:)`](cancreatepostscriptsubset(__)~4078a7.md) — Determines whether Core Graphics can create a subset of the font in PostScript format.
- [`createPostScriptSubset(subsetName:format:glyphs:count:encoding:)`](createpostscriptsubset(subsetname_format_glyphs_count_encoding_)~b49d16.md) — Creates a subset of the font in the specified PostScript format.
- [`CGFontPostScriptFormat`](../cgfontpostscriptformat.md) — Possible formats for a PostScript font subset.
- [`createPostScriptEncoding(encoding:)`](createpostscriptencoding(encoding_)~1777a7.md) — Creates a PostScript encoding of a font.
