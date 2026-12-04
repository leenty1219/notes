---
title: "CTFontGetLigatureCaretPositions(_:_:_:_:)"
path: /documentation/coretext/ctfontgetligaturecaretpositions(_:_:_:_:)
url: https://developer.apple.com/documentation/coretext/ctfontgetligaturecaretpositions(_:_:_:_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontGetLigatureCaretPositions(_:_:_:_:)

*Function*

Returns caret positions within a glyph.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontGetLigatureCaretPositions(_ font: CTFont, _ glyph: CGGlyph, _ positions: UnsafeMutablePointer<CGFloat>?, _ maxPositions: CFIndex) -> CFIndex
```

## Parameters

- `font`: A reference to the font to use.
- `glyph`: A reference to the glyph.
- `positions`: A buffer of at least `maxPositions` to receive the ligature caret positions for `glyph`.
- `maxPositions`: The maximum number of positions to return.

## Return Value

The maximum number of caret positions for the specified glyph

## Discussion

This function is used to obtain caret positions for a specific glyph. The return value is the maximum number of positions possible, and the function will populate the caller’s `positions` buffer with available positions if possible. This function might not be able to produce positions if the font does not have the appropriate data, in which case it will return 0.

## See Also

### Working with Glyphs

- [`CTFontGetGlyphsForCharacters(_:_:_:_:)`](ctfontgetglyphsforcharacters(________)~f3c262.md) — Performs basic character-to-glyph mapping.
- [`CTFontDrawGlyphs(_:_:_:_:_:)`](ctfontdrawglyphs(__________)~930adf.md) — Renders the given glyphs of a font at the specified positions in the supplied graphics context.
