---
title: "backwards"
path: /documentation/foundation/nsstring/compareoptions/backwards
url: https://developer.apple.com/documentation/foundation/nsstring/compareoptions/backwards
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# backwards

*Type Property*

Search from end of source string.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var backwards: NSString.CompareOptions { get }
```

## See Also

### Constants

- [`caseInsensitive`](caseinsensitive.md) — A case-insensitive search.
- [`literal`](literal.md) — Exact character-by-character equivalence.
- [`anchored`](anchored.md) — Search is limited to start (or end, if `NSBackwardsSearch`) of source string.
- [`numeric`](numeric.md) — Numbers within strings are compared using numeric value, that is, `Name2.txt` < `Name7.txt` < `Name25.txt`.
- [`diacriticInsensitive`](diacriticinsensitive.md) — Search ignores diacritic marks.
- [`widthInsensitive`](widthinsensitive.md) — Search ignores width differences in characters that have full-width and half-width forms, as occurs in East Asian character sets.
- [`forcedOrdering`](forcedordering.md) — Comparisons are forced to return either `NSOrderedAscending` or `NSOrderedDescending` if the strings are equivalent but not strictly equal.
- [`regularExpression`](regularexpression.md) — The search string is treated as an ICU-compatible regular expression. If set, no other options can apply except [`caseInsensitive`](caseinsensitive.md) and [`anchored`](anchored.md). You can use this option only with the `rangeOfString:`...
