---
title: "createPostScriptSubset(subsetName:format:glyphs:count:encoding:)"
path: /documentation/coregraphics/cgfont/createpostscriptsubset(subsetname:format:glyphs:count:encoding:)
url: https://developer.apple.com/documentation/coregraphics/cgfont/createpostscriptsubset(subsetname:format:glyphs:count:encoding:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# createPostScriptSubset(subsetName:format:glyphs:count:encoding:)

*Instance Method*

Creates a subset of the font in the specified PostScript format.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func createPostScriptSubset(subsetName: CFString, format: CGFontPostScriptFormat, glyphs: UnsafePointer<CGGlyph>?, count: Int, encoding: UnsafePointer<CGGlyph>?) -> CFData?
```

## Parameters

- `subsetName`: The name of the subset.
- `format`: The PostScript format of the font.
- `glyphs`: An array that contains the glyphs in the subset.
- `count`: The number of glyphs specified by the `glyphs` array.
- `encoding`: The default encoding for the subset. You can pass `nil` if you do not want to specify an encoding.

## Return Value

A subset of the font created from the supplied parameters.

## Discussion

For more information on PostScript format, see *Adobe Type 1 Font Format*, which is available from [http://partners.adobe.com/](http://partners.adobe.com/).

## See Also

### Working with PostScript Fonts

- [`postScriptName`](postscriptname.md) — Obtains the PostScript name of a font.
- [`canCreatePostScriptSubset(_:)`](cancreatepostscriptsubset(__)~4078a7.md) — Determines whether Core Graphics can create a subset of the font in PostScript format.
- [`CGFontPostScriptFormat`](../cgfontpostscriptformat.md) — Possible formats for a PostScript font subset.
- [`createPostScriptEncoding(encoding:)`](createpostscriptencoding(encoding_)~1777a7.md) — Creates a PostScript encoding of a font.
