---
title: "nonMonotonic"
path: /documentation/coretext/ctrunstatus/nonmonotonic
url: https://developer.apple.com/documentation/coretext/ctrunstatus/nonmonotonic
kind: property
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# nonMonotonic

*Type Property*

The run isn’t in strictly increasing or decreasing order.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var nonMonotonic: CTRunStatus { get }
```

## Discussion

The run is reordered so that the string indices associated with the glyphs aren’t in strictly increasing (for left-to-right runs) or decreasing (for right-to-left runs) order.

## See Also

### Constants

- [`rightToLeft`](righttoleft.md) — The run proceeds from right to left.
- [`hasNonIdentityMatrix`](hasnonidentitymatrix.md) — The run requires a specific text matrix to be set in the current Core Graphics context for proper drawing.
