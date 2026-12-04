---
title: "CTRunGetGlyphs(_:_:_:)"
path: /documentation/coretext/ctrungetglyphs(_:_:_:)
url: https://developer.apple.com/documentation/coretext/ctrungetglyphs(_:_:_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTRunGetGlyphs(_:_:_:)

*Function*

Copies a range of glyphs into a user-provided buffer.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTRunGetGlyphs(_ run: CTRun, _ range: CFRange, _ buffer: UnsafeMutablePointer<CGGlyph>)
```

## Parameters

- `run`: The run from which to copy glyphs.
- `range`: The range of glyphs to copy. If the length of the range is set to `0`, then the copy operation continues from the range’s start index to the end of the run.
- `buffer`: The buffer the glyphs are copied to. The buffer must be allocated to at least the value specified by the range’s length.

## See Also

### Getting Glyph Run Data

- [`CTRunGetGlyphCount(_:)`](ctrungetglyphcount(__)~3c5f79.md) — Gets the glyph count for the run.
- [`CTRunGetAttributes(_:)`](ctrungetattributes(__)~09a9b0.md) — Returns the attribute dictionary that was used to create the glyph run.
- [`CTRunGetStatus(_:)`](ctrungetstatus(__)~c2cb73.md) — Returns the run’s status.
- [`CTRunGetGlyphsPtr(_:)`](ctrungetglyphsptr(__)~a27400.md) — Returns a direct pointer for the glyph array stored in the run.
- [`CTRunGetPositionsPtr(_:)`](ctrungetpositionsptr(__)~923bb4.md) — Returns a direct pointer for the glyph position array stored in the run.
- [`CTRunGetPositions(_:_:_:)`](ctrungetpositions(______)~96034e.md) — Copies a range of glyph positions into a user-provided buffer.
- [`CTRunGetAdvancesPtr(_:)`](ctrungetadvancesptr(__)~4e10d9.md) — Returns a direct pointer for the glyph advance array stored in the run.
- [`CTRunGetAdvances(_:_:_:)`](ctrungetadvances(______)~8c7e98.md) — Copies a range of glyph advances into a user-provided buffer.
- [`CTRunGetStringIndicesPtr(_:)`](ctrungetstringindicesptr(__)~91bb4f.md) — Returns a direct pointer for the string indices stored in the run.
- [`CTRunGetStringIndices(_:_:_:)`](ctrungetstringindices(______)~77067e.md) — Copies a range of string indices into a user-provided buffer.
- [`CTRunGetStringRange(_:)`](ctrungetstringrange(__)~6dcc1f.md) — Gets the range of characters that originally spawned the glyphs in the run.
