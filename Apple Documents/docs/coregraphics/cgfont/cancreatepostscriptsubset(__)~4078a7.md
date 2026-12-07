---
title: "canCreatePostScriptSubset(_:)"
path: /documentation/coregraphics/cgfont/cancreatepostscriptsubset(_:)
url: https://developer.apple.com/documentation/coregraphics/cgfont/cancreatepostscriptsubset(_:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# canCreatePostScriptSubset(_:)

*Instance Method*

Determines whether Core Graphics can create a subset of the font in PostScript format.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func canCreatePostScriptSubset(_ format: CGFontPostScriptFormat) -> Bool
```

## Parameters

- `format`: A PostScript font format.

## Return Value

Returns `true` if a subset in the PostScript format can be created for the font; `false` otherwise.

## Discussion

For more information on PostScript format, see *Adobe Type 1 Font Format*, which is available from [http://partners.adobe.com/](http://partners.adobe.com/).

## See Also

### Working with PostScript Fonts

- [`postScriptName`](postscriptname.md) — Obtains the PostScript name of a font.
- [`createPostScriptSubset(subsetName:format:glyphs:count:encoding:)`](createpostscriptsubset(subsetname_format_glyphs_count_encoding_)~b49d16.md) — Creates a subset of the font in the specified PostScript format.
- [`CGFontPostScriptFormat`](../cgfontpostscriptformat.md) — Possible formats for a PostScript font subset.
- [`createPostScriptEncoding(encoding:)`](createpostscriptencoding(encoding_)~1777a7.md) — Creates a PostScript encoding of a font.
