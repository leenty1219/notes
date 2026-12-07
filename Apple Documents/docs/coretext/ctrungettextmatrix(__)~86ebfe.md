---
title: "CTRunGetTextMatrix(_:)"
path: /documentation/coretext/ctrungettextmatrix(_:)
url: https://developer.apple.com/documentation/coretext/ctrungettextmatrix(_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTRunGetTextMatrix(_:)

*Function*

Returns the text matrix needed to draw this run.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTRunGetTextMatrix(_ run: CTRun) -> CGAffineTransform
```

## Parameters

- `run`: The run object from which to get the text matrix.

## Return Value

A [`CGAffineTransform`](../corefoundation/cgaffinetransform.md) structure.

## Discussion

To properly draw the glyphs in a run, the fields `tx` and `ty` of the [`CGAffineTransform`](../corefoundation/cgaffinetransform.md) returned by this function should be set to the current text position.

## See Also

### Drawing the Glyph Run

- [`CTRunDraw(_:_:_:)`](ctrundraw(______)~1ecf3a.md) — Draws a complete run or part of one.
