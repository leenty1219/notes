---
title: "CTLineGetImageBounds(_:_:)"
path: /documentation/coretext/ctlinegetimagebounds(_:_:)
url: https://developer.apple.com/documentation/coretext/ctlinegetimagebounds(_:_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTLineGetImageBounds(_:_:)

*Function*

Calculates the image bounds for a line.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTLineGetImageBounds(_ line: CTLine, _ context: CGContext?) -> CGRect
```

## Parameters

- `line`: The line whose image bounds are calculated.
- `context`: The context for which the image bounds are calculated. This is required because the context could have settings in it that would cause changes in the image bounds.

## Return Value

A rectangle that tightly encloses the paths of the line’s glyphs, or, if the line or context is invalid, [`CGRectNull`](../coregraphics/cgrectnull.md).

## See Also

### Measuring Lines

- [`CTLineGetTypographicBounds(_:_:_:_:)`](ctlinegettypographicbounds(________)~4316db.md) — Calculates the typographic bounds of a line.
- [`CTLineGetTrailingWhitespaceWidth(_:)`](ctlinegettrailingwhitespacewidth(__)~2719f3.md) — Returns the trailing whitespace width for a line.
