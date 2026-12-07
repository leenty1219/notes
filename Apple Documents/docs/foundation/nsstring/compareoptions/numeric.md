---
title: "numeric"
path: /documentation/foundation/nsstring/compareoptions/numeric
url: https://developer.apple.com/documentation/foundation/nsstring/compareoptions/numeric
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# numeric

*Type Property*

Numbers within strings are compared using numeric value, that is, `Name2.txt` < `Name7.txt` < `Name25.txt`.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var numeric: NSString.CompareOptions { get }
```

## Discussion

Numeric comparison only applies to the numerals in the string, not other characters that would have meaning in a numeric representation such as a negative sign, a comma, or a decimal point.

This option only applies to compare methods, not find.

## See Also

### Constants

- [`caseInsensitive`](caseinsensitive.md) — A case-insensitive search.
- [`literal`](literal.md) — Exact character-by-character equivalence.
- [`backwards`](backwards.md) — Search from end of source string.
- [`anchored`](anchored.md) — Search is limited to start (or end, if `NSBackwardsSearch`) of source string.
- [`diacriticInsensitive`](diacriticinsensitive.md) — Search ignores diacritic marks.
- [`widthInsensitive`](widthinsensitive.md) — Search ignores width differences in characters that have full-width and half-width forms, as occurs in East Asian character sets.
- [`forcedOrdering`](forcedordering.md) — Comparisons are forced to return either `NSOrderedAscending` or `NSOrderedDescending` if the strings are equivalent but not strictly equal.
- [`regularExpression`](regularexpression.md) — The search string is treated as an ICU-compatible regular expression. If set, no other options can apply except [`caseInsensitive`](caseinsensitive.md) and [`anchored`](anchored.md). You can use this option only with the `rangeOfString:`...
