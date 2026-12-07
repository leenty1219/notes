---
title: "CTRunGetAttributes(_:)"
path: /documentation/coretext/ctrungetattributes(_:)
url: https://developer.apple.com/documentation/coretext/ctrungetattributes(_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTRunGetAttributes(_:)

*Function*

Returns the attribute dictionary that was used to create the glyph run.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTRunGetAttributes(_ run: CTRun) -> CFDictionary
```

## Parameters

- `run`: The run for which to return attributes.

## Return Value

A valid [`CFDictionary`](../corefoundation/cfdictionary.md) or `NULL` on error or if the run has no attributes.

## Discussion

The dictionary returned is either the same one that was set as an attribute dictionary on the original attributed string or a dictionary that has been manufactured by the layout engine. Attribute dictionaries can be manufactured in the case of font substitution or if the run is missing critical attributes.

## See Also

### Getting Glyph Run Data

- [`CTRunGetGlyphCount(_:)`](ctrungetglyphcount(__)~3c5f79.md) — Gets the glyph count for the run.
- [`CTRunGetStatus(_:)`](ctrungetstatus(__)~c2cb73.md) — Returns the run’s status.
- [`CTRunGetGlyphsPtr(_:)`](ctrungetglyphsptr(__)~a27400.md) — Returns a direct pointer for the glyph array stored in the run.
- [`CTRunGetGlyphs(_:_:_:)`](ctrungetglyphs(______)~cbcac1.md) — Copies a range of glyphs into a user-provided buffer.
- [`CTRunGetPositionsPtr(_:)`](ctrungetpositionsptr(__)~923bb4.md) — Returns a direct pointer for the glyph position array stored in the run.
- [`CTRunGetPositions(_:_:_:)`](ctrungetpositions(______)~96034e.md) — Copies a range of glyph positions into a user-provided buffer.
- [`CTRunGetAdvancesPtr(_:)`](ctrungetadvancesptr(__)~4e10d9.md) — Returns a direct pointer for the glyph advance array stored in the run.
- [`CTRunGetAdvances(_:_:_:)`](ctrungetadvances(______)~8c7e98.md) — Copies a range of glyph advances into a user-provided buffer.
- [`CTRunGetStringIndicesPtr(_:)`](ctrungetstringindicesptr(__)~91bb4f.md) — Returns a direct pointer for the string indices stored in the run.
- [`CTRunGetStringIndices(_:_:_:)`](ctrungetstringindices(______)~77067e.md) — Copies a range of string indices into a user-provided buffer.
- [`CTRunGetStringRange(_:)`](ctrungetstringrange(__)~6dcc1f.md) — Gets the range of characters that originally spawned the glyphs in the run.
