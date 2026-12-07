---
title: "CTLineGetStringRange(_:)"
path: /documentation/coretext/ctlinegetstringrange(_:)
url: https://developer.apple.com/documentation/coretext/ctlinegetstringrange(_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTLineGetStringRange(_:)

*Function*

Gets the range of characters that originally spawned the glyphs in the line.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTLineGetStringRange(_ line: CTLine) -> CFRange
```

## Parameters

- `line`: The line from which to obtain the string range.

## Return Value

A [`CFRange`](../corefoundation/cfrange.md) structure that contains the range over the backing store string that spawned the glyphs, or if the function fails for any reason, an empty range.

## See Also

### Getting Line Data

- [`CTLineGetGlyphCount(_:)`](ctlinegetglyphcount(__)~cd198a.md) — Returns the total glyph count for the line object.
- [`CTLineGetGlyphRuns(_:)`](ctlinegetglyphruns(__)~f289bc.md) — Returns the array of glyph runs that make up the line object.
- [`CTLineGetPenOffsetForFlush(_:_:_:)`](ctlinegetpenoffsetforflush(______)~704f4d.md) — Gets the pen offset required to draw flush text.
