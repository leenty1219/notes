---
title: "createPostScriptEncoding(encoding:)"
path: /documentation/coregraphics/cgfont/createpostscriptencoding(encoding:)
url: https://developer.apple.com/documentation/coregraphics/cgfont/createpostscriptencoding(encoding:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# createPostScriptEncoding(encoding:)

*Instance Method*

Creates a PostScript encoding of a font.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func createPostScriptEncoding(encoding: UnsafePointer<CGGlyph>?) -> CFData?
```

## Parameters

- `encoding`: The encoding to use.

## Return Value

A PostScript encoding of the font that contains glyphs in the specified encoding.

## Discussion

For more information on PostScript format, see *Adobe Type 1 Font Format*, which is available from [http://partners.adobe.com/](http://partners.adobe.com/).

## See Also

### Working with PostScript Fonts

- [`postScriptName`](postscriptname.md) — Obtains the PostScript name of a font.
- [`canCreatePostScriptSubset(_:)`](cancreatepostscriptsubset(__)~4078a7.md) — Determines whether Core Graphics can create a subset of the font in PostScript format.
- [`createPostScriptSubset(subsetName:format:glyphs:count:encoding:)`](createpostscriptsubset(subsetname_format_glyphs_count_encoding_)~b49d16.md) — Creates a subset of the font in the specified PostScript format.
- [`CGFontPostScriptFormat`](../cgfontpostscriptformat.md) — Possible formats for a PostScript font subset.
