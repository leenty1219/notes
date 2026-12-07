---
title: "CTRunGetStringIndicesPtr(_:)"
path: /documentation/coretext/ctrungetstringindicesptr(_:)
url: https://developer.apple.com/documentation/coretext/ctrungetstringindicesptr(_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTRunGetStringIndicesPtr(_:)

*Function*

Returns a direct pointer for the string indices stored in the run.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTRunGetStringIndicesPtr(_ run: CTRun) -> UnsafePointer<CFIndex>?
```

## Parameters

- `run`: The run for which to return string indices.

## Return Value

A valid pointer to an array of [`CFIndex`](../corefoundation/cfindex.md) structures, or `NULL`.

## Discussion

The indices are the character indices that originally spawned the glyphs that make up the run. They can be used to map the glyphs in the run back to the characters in the backing store. The string indices array will have a length equal to the value returned by [`CTRunGetGlyphCount(_:)`](ctrungetglyphcount(__)~3c5f79.md). The caller should be prepared for this function to return `NULL` even if there are glyphs in the stream. If this function returns `NULL`, the caller must allocate its own buffer and call [`CTRunGetStringIndices(_:_:_:)`](ctrungetstringindices(______)~77067e.md) to fetch the indices.

## See Also

### Getting Glyph Run Data

- [`CTRunGetGlyphCount(_:)`](ctrungetglyphcount(__)~3c5f79.md) — Gets the glyph count for the run.
- [`CTRunGetAttributes(_:)`](ctrungetattributes(__)~09a9b0.md) — Returns the attribute dictionary that was used to create the glyph run.
- [`CTRunGetStatus(_:)`](ctrungetstatus(__)~c2cb73.md) — Returns the run’s status.
- [`CTRunGetGlyphsPtr(_:)`](ctrungetglyphsptr(__)~a27400.md) — Returns a direct pointer for the glyph array stored in the run.
- [`CTRunGetGlyphs(_:_:_:)`](ctrungetglyphs(______)~cbcac1.md) — Copies a range of glyphs into a user-provided buffer.
- [`CTRunGetPositionsPtr(_:)`](ctrungetpositionsptr(__)~923bb4.md) — Returns a direct pointer for the glyph position array stored in the run.
- [`CTRunGetPositions(_:_:_:)`](ctrungetpositions(______)~96034e.md) — Copies a range of glyph positions into a user-provided buffer.
- [`CTRunGetAdvancesPtr(_:)`](ctrungetadvancesptr(__)~4e10d9.md) — Returns a direct pointer for the glyph advance array stored in the run.
- [`CTRunGetAdvances(_:_:_:)`](ctrungetadvances(______)~8c7e98.md) — Copies a range of glyph advances into a user-provided buffer.
- [`CTRunGetStringIndices(_:_:_:)`](ctrungetstringindices(______)~77067e.md) — Copies a range of string indices into a user-provided buffer.
- [`CTRunGetStringRange(_:)`](ctrungetstringrange(__)~6dcc1f.md) — Gets the range of characters that originally spawned the glyphs in the run.
