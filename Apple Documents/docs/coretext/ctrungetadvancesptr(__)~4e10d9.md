---
title: "CTRunGetAdvancesPtr(_:)"
path: /documentation/coretext/ctrungetadvancesptr(_:)
url: https://developer.apple.com/documentation/coretext/ctrungetadvancesptr(_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTRunGetAdvancesPtr(_:)

*Function*

Returns a direct pointer for the glyph advance array stored in the run.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTRunGetAdvancesPtr(_ run: CTRun) -> UnsafePointer<CGSize>?
```

## Parameters

- `run`: The run whose advances you wish to access.

## Return Value

A valid pointer to an array of `CGSize` structures representing the glyph advance array or `NULL`.

## Discussion

The advance array will have a length equal to the value returned by [`CTRunGetGlyphCount(_:)`](ctrungetglyphcount(__)~3c5f79.md). The caller should be prepared for this function to return `NULL` even if there are glyphs in the stream. Should this function return `NULL`, the caller needs allocate its own buffer and call [`CTRunGetAdvances(_:_:_:)`](ctrungetadvances(______)~8c7e98.md) to fetch the advances. Note that advances alone are not sufficient for correctly positioning glyphs in a line, as a run may have a non-identity matrix or the initial glyph in a line may have a non-zero origin; callers should consider using positions instead.

## See Also

### Getting Glyph Run Data

- [`CTRunGetGlyphCount(_:)`](ctrungetglyphcount(__)~3c5f79.md) — Gets the glyph count for the run.
- [`CTRunGetAttributes(_:)`](ctrungetattributes(__)~09a9b0.md) — Returns the attribute dictionary that was used to create the glyph run.
- [`CTRunGetStatus(_:)`](ctrungetstatus(__)~c2cb73.md) — Returns the run’s status.
- [`CTRunGetGlyphsPtr(_:)`](ctrungetglyphsptr(__)~a27400.md) — Returns a direct pointer for the glyph array stored in the run.
- [`CTRunGetGlyphs(_:_:_:)`](ctrungetglyphs(______)~cbcac1.md) — Copies a range of glyphs into a user-provided buffer.
- [`CTRunGetPositionsPtr(_:)`](ctrungetpositionsptr(__)~923bb4.md) — Returns a direct pointer for the glyph position array stored in the run.
- [`CTRunGetPositions(_:_:_:)`](ctrungetpositions(______)~96034e.md) — Copies a range of glyph positions into a user-provided buffer.
- [`CTRunGetAdvances(_:_:_:)`](ctrungetadvances(______)~8c7e98.md) — Copies a range of glyph advances into a user-provided buffer.
- [`CTRunGetStringIndicesPtr(_:)`](ctrungetstringindicesptr(__)~91bb4f.md) — Returns a direct pointer for the string indices stored in the run.
- [`CTRunGetStringIndices(_:_:_:)`](ctrungetstringindices(______)~77067e.md) — Copies a range of string indices into a user-provided buffer.
- [`CTRunGetStringRange(_:)`](ctrungetstringrange(__)~6dcc1f.md) — Gets the range of characters that originally spawned the glyphs in the run.
