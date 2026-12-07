---
title: "hasNonIdentityMatrix"
path: /documentation/coretext/ctrunstatus/hasnonidentitymatrix
url: https://developer.apple.com/documentation/coretext/ctrunstatus/hasnonidentitymatrix
kind: property
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# hasNonIdentityMatrix

*Type Property*

The run requires a specific text matrix to be set in the current Core Graphics context for proper drawing.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var hasNonIdentityMatrix: CTRunStatus { get }
```

## See Also

### Constants

- [`rightToLeft`](righttoleft.md) — The run proceeds from right to left.
- [`nonMonotonic`](nonmonotonic.md) — The run isn’t in strictly increasing or decreasing order.
