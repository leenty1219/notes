---
title: "CTFramePathFillRule.evenOdd"
path: /documentation/coretext/ctframepathfillrule/evenodd
url: https://developer.apple.com/documentation/coretext/ctframepathfillrule/evenodd
kind: case
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTFramePathFillRule.evenOdd

*Case*

Paints the area using the even-odd fill rule.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
case evenOdd
```

## Discussion

Text is filled in the area that would be painted if the path were given to [`CGContextEOFillPath`](../../coregraphics/cgcontexteofillpath.md).

## See Also

### Enumeration Cases

- [`CTFramePathFillRule.windingNumber`](windingnumber.md) — Paints the area using the nonzero winding number rule.
