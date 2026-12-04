---
title: "CTLineGetPenOffsetForFlush(_:_:_:)"
path: /documentation/coretext/ctlinegetpenoffsetforflush(_:_:_:)
url: https://developer.apple.com/documentation/coretext/ctlinegetpenoffsetforflush(_:_:_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTLineGetPenOffsetForFlush(_:_:_:)

*Function*

Gets the pen offset required to draw flush text.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTLineGetPenOffsetForFlush(_ line: CTLine, _ flushFactor: CGFloat, _ flushWidth: Double) -> Double
```

## Parameters

- `line`: The line from which to obtain a flush position.
- `flushFactor`: Determines the type of flushness. A `flushFactor` of `0` or less indicates left flush. A `flushFactor` of `1.0` or more indicates right flush. Flush factors between `0` and `1.0` indicate varying degrees of center flush, with a value of `0.5` being totally center flush.
- `flushWidth`: Specifies the width to which the flushness operation should apply.

## Return Value

The offset from the current pen position for the flush operation.

## See Also

### Getting Line Data

- [`CTLineGetGlyphCount(_:)`](ctlinegetglyphcount(__)~cd198a.md) — Returns the total glyph count for the line object.
- [`CTLineGetGlyphRuns(_:)`](ctlinegetglyphruns(__)~f289bc.md) — Returns the array of glyph runs that make up the line object.
- [`CTLineGetStringRange(_:)`](ctlinegetstringrange(__)~98616a.md) — Gets the range of characters that originally spawned the glyphs in the line.
