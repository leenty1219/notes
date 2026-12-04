---
title: "CTLineGetGlyphCount(_:)"
path: /documentation/coretext/ctlinegetglyphcount(_:)
url: https://developer.apple.com/documentation/coretext/ctlinegetglyphcount(_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTLineGetGlyphCount(_:)

*Function*

Returns the total glyph count for the line object.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTLineGetGlyphCount(_ line: CTLine) -> CFIndex
```

## Parameters

- `line`: The line whose glyph count is returned.

## Return Value

The total glyph count for the line passed in.

## Discussion

The total glyph count is equal to the sum of all of the glyphs in the glyph runs forming the line.

## See Also

### Getting Line Data

- [`CTLineGetGlyphRuns(_:)`](ctlinegetglyphruns(__)~f289bc.md) — Returns the array of glyph runs that make up the line object.
- [`CTLineGetStringRange(_:)`](ctlinegetstringrange(__)~98616a.md) — Gets the range of characters that originally spawned the glyphs in the line.
- [`CTLineGetPenOffsetForFlush(_:_:_:)`](ctlinegetpenoffsetforflush(______)~704f4d.md) — Gets the pen offset required to draw flush text.
