---
title: "widthInsensitive"
path: /documentation/foundation/nsstring/compareoptions/widthinsensitive
url: https://developer.apple.com/documentation/foundation/nsstring/compareoptions/widthinsensitive
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# widthInsensitive

*Type Property*

Search ignores width differences in characters that have full-width and half-width forms, as occurs in East Asian character sets.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var widthInsensitive: NSString.CompareOptions { get }
```

## Discussion

For example, with this option, the full-width Latin small letter ‘ａ’ (`U+FF41`) is equal to the basic Latin small letter ‘a’ (`U+0061`).

## See Also

### Constants

- [`caseInsensitive`](caseinsensitive.md) — A case-insensitive search.
- [`literal`](literal.md) — Exact character-by-character equivalence.
- [`backwards`](backwards.md) — Search from end of source string.
- [`anchored`](anchored.md) — Search is limited to start (or end, if `NSBackwardsSearch`) of source string.
- [`numeric`](numeric.md) — Numbers within strings are compared using numeric value, that is, `Name2.txt` < `Name7.txt` < `Name25.txt`.
- [`diacriticInsensitive`](diacriticinsensitive.md) — Search ignores diacritic marks.
- [`forcedOrdering`](forcedordering.md) — Comparisons are forced to return either `NSOrderedAscending` or `NSOrderedDescending` if the strings are equivalent but not strictly equal.
- [`regularExpression`](regularexpression.md) — The search string is treated as an ICU-compatible regular expression. If set, no other options can apply except [`caseInsensitive`](caseinsensitive.md) and [`anchored`](anchored.md). You can use this option only with the `rangeOfString:`...
