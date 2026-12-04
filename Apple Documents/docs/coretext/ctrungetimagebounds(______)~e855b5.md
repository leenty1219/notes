---
title: "CTRunGetImageBounds(_:_:_:)"
path: /documentation/coretext/ctrungetimagebounds(_:_:_:)
url: https://developer.apple.com/documentation/coretext/ctrungetimagebounds(_:_:_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTRunGetImageBounds(_:_:_:)

*Function*

Calculates the image bounds for a glyph range.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTRunGetImageBounds(_ run: CTRun, _ context: CGContext?, _ range: CFRange) -> CGRect
```

## Parameters

- `run`: The run for which to calculate the image bounds.
- `context`: The context for the image bounds being calculated. This is required because the context could have settings in it that would cause changes in the image bounds.
- `range`: The portion of the run to measure. If the length of the range is set to `0`, then the measure operation continues from the start index of the range to the end of the run.

## Return Value

A rectangle that tightly encloses the paths of the run’s glyphs, or, if `run`, `context`, or `range` is invalid, [`CGRectNull`](../coregraphics/cgrectnull.md).

## See Also

### Measuring the Glyph Run

- [`CTLineGetBoundsWithOptions(_:_:)`](ctlinegetboundswithoptions(____)~6f507d.md) — Calculates the bounds for a line.
- [`CTRunGetTypographicBounds(_:_:_:_:_:)`](ctrungettypographicbounds(__________)~32b6e3.md) — Gets the typographic bounds of the run.
- [`CTRunGetBaseAdvancesAndOrigins(_:_:_:_:)`](ctrungetbaseadvancesandorigins(________)~6b7c05.md) — Copies a range of base advances and origins into user-provided buffers.
