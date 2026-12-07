---
title: "CTLineGetBoundsWithOptions(_:_:)"
path: /documentation/coretext/ctlinegetboundswithoptions(_:_:)
url: https://developer.apple.com/documentation/coretext/ctlinegetboundswithoptions(_:_:)
kind: func
module: Core Text
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTLineGetBoundsWithOptions(_:_:)

*Function*

Calculates the bounds for a line.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTLineGetBoundsWithOptions(_ line: CTLine, _ options: CTLineBoundsOptions) -> CGRect
```

## Parameters

- `line`: The line for which you calculate the bounds.
- `options`: Desired options or `0` if none.

## Return Value

The bounds of the line as specified by the type and options, such that the coordinate origin is coincident with the line origin and the rect origin is at the bottom left. If the line is invalid, this function will return [`CGRectNull`](../coregraphics/cgrectnull.md).

## See Also

### Related Documentation

- [`CTLineBoundsOptions`](ctlineboundsoptions.md) — Options for getting the bounds of a line of text.

### Measuring the Glyph Run

- [`CTRunGetTypographicBounds(_:_:_:_:_:)`](ctrungettypographicbounds(__________)~32b6e3.md) — Gets the typographic bounds of the run.
- [`CTRunGetImageBounds(_:_:_:)`](ctrungetimagebounds(______)~e855b5.md) — Calculates the image bounds for a glyph range.
- [`CTRunGetBaseAdvancesAndOrigins(_:_:_:_:)`](ctrungetbaseadvancesandorigins(________)~6b7c05.md) — Copies a range of base advances and origins into user-provided buffers.
