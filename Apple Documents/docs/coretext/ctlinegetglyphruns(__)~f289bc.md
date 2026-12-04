---
title: "CTLineGetGlyphRuns(_:)"
path: /documentation/coretext/ctlinegetglyphruns(_:)
url: https://developer.apple.com/documentation/coretext/ctlinegetglyphruns(_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTLineGetGlyphRuns(_:)

*Function*

Returns the array of glyph runs that make up the line object.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTLineGetGlyphRuns(_ line: CTLine) -> CFArray
```

## Parameters

- `line`: The line whose glyph run array is returned.

## Return Value

A [`CFArray`](../corefoundation/cfarray.md) containing the CTRun objects that make up the line.

## See Also

### Getting Line Data

- [`CTLineGetGlyphCount(_:)`](ctlinegetglyphcount(__)~cd198a.md) — Returns the total glyph count for the line object.
- [`CTLineGetStringRange(_:)`](ctlinegetstringrange(__)~98616a.md) — Gets the range of characters that originally spawned the glyphs in the line.
- [`CTLineGetPenOffsetForFlush(_:_:_:)`](ctlinegetpenoffsetforflush(______)~704f4d.md) — Gets the pen offset required to draw flush text.
