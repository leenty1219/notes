---
title: "CTRunGetStatus(_:)"
path: /documentation/coretext/ctrungetstatus(_:)
url: https://developer.apple.com/documentation/coretext/ctrungetstatus(_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTRunGetStatus(_:)

*Function*

Returns the run’s status.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTRunGetStatus(_ run: CTRun) -> CTRunStatus
```

## Parameters

- `run`: The run for which to return the status.

## Return Value

The run’s status.

## Discussion

Runs have status that can be used to expedite certain operations. Knowing the direction and ordering of a run’s glyphs can aid in string index analysis, whereas knowing whether the positions reference the identity text matrix can avoid expensive comparisons. This status is provided as a convenience, because this information is not strictly necessary but can be helpful in some circumstances.

## See Also

### Getting Glyph Run Data

- [`CTRunGetGlyphCount(_:)`](ctrungetglyphcount(__)~3c5f79.md) — Gets the glyph count for the run.
- [`CTRunGetAttributes(_:)`](ctrungetattributes(__)~09a9b0.md) — Returns the attribute dictionary that was used to create the glyph run.
- [`CTRunGetGlyphsPtr(_:)`](ctrungetglyphsptr(__)~a27400.md) — Returns a direct pointer for the glyph array stored in the run.
- [`CTRunGetGlyphs(_:_:_:)`](ctrungetglyphs(______)~cbcac1.md) — Copies a range of glyphs into a user-provided buffer.
- [`CTRunGetPositionsPtr(_:)`](ctrungetpositionsptr(__)~923bb4.md) — Returns a direct pointer for the glyph position array stored in the run.
- [`CTRunGetPositions(_:_:_:)`](ctrungetpositions(______)~96034e.md) — Copies a range of glyph positions into a user-provided buffer.
- [`CTRunGetAdvancesPtr(_:)`](ctrungetadvancesptr(__)~4e10d9.md) — Returns a direct pointer for the glyph advance array stored in the run.
- [`CTRunGetAdvances(_:_:_:)`](ctrungetadvances(______)~8c7e98.md) — Copies a range of glyph advances into a user-provided buffer.
- [`CTRunGetStringIndicesPtr(_:)`](ctrungetstringindicesptr(__)~91bb4f.md) — Returns a direct pointer for the string indices stored in the run.
- [`CTRunGetStringIndices(_:_:_:)`](ctrungetstringindices(______)~77067e.md) — Copies a range of string indices into a user-provided buffer.
- [`CTRunGetStringRange(_:)`](ctrungetstringrange(__)~6dcc1f.md) — Gets the range of characters that originally spawned the glyphs in the run.
