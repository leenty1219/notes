---
title: "CTFontDrawGlyphs(_:_:_:_:_:)"
path: /documentation/coretext/ctfontdrawglyphs(_:_:_:_:_:)
url: https://developer.apple.com/documentation/coretext/ctfontdrawglyphs(_:_:_:_:_:)
kind: func
module: Core Text
platforms: "iOS 4.2+, iPadOS 4.2+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontDrawGlyphs(_:_:_:_:_:)

*Function*

Renders the given glyphs of a font at the specified positions in the supplied graphics context.

**Availability:** iOS 4.2+, iPadOS 4.2+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontDrawGlyphs(_ font: CTFont, _ glyphs: UnsafePointer<CGGlyph>, _ positions: UnsafePointer<CGPoint>, _ count: Int, _ context: CGContext)
```

## Parameters

- `font`: The font with glyphs to render. If the font has a size or matrix attribute, `context` is set with these values.
- `glyphs`: The glyphs to be rendered. The glyphs should be the result of proper Unicode text layout operations (such as with `CTLine`). Functions such as [`CTFontGetGlyphsForCharacters(_:_:_:_:)`](ctfontgetglyphsforcharacters(________)~f3c262.md) do not perform any Unicode text layout.
- `positions`: The positions (origins) for each glyph in `glyphs`. The positions are in user space. The number of positions passed in must match the number of glyphs (in `glyphs`).
- `count`: The number of glyphs to be rendered from the `glyphs` array.
- `context`: The graphics context used to render the glyphs.

## Discussion

This function modifies graphics state including font, text size, and text matrix if these attributes are specified in `font`. These attributes are not restored.

## See Also

### Working with Glyphs

- [`CTFontGetGlyphsForCharacters(_:_:_:_:)`](ctfontgetglyphsforcharacters(________)~f3c262.md) — Performs basic character-to-glyph mapping.
- [`CTFontGetLigatureCaretPositions(_:_:_:_:)`](ctfontgetligaturecaretpositions(________)~06b08c.md) — Returns caret positions within a glyph.
