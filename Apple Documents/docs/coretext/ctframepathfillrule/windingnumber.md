---
title: "CTFramePathFillRule.windingNumber"
path: /documentation/coretext/ctframepathfillrule/windingnumber
url: https://developer.apple.com/documentation/coretext/ctframepathfillrule/windingnumber
kind: case
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTFramePathFillRule.windingNumber

*Case*

Paints the area using the nonzero winding number rule.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
case windingNumber
```

## Discussion

Text is filled in the area that would be painted if the path were given to [`CGContextFillPath`](../../coregraphics/cgcontextfillpath.md).

## See Also

### Enumeration Cases

- [`CTFramePathFillRule.evenOdd`](evenodd.md) — Paints the area using the even-odd fill rule.
