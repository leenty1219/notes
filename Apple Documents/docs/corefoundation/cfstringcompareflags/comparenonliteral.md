---
title: "compareNonliteral"
path: /documentation/corefoundation/cfstringcompareflags/comparenonliteral
url: https://developer.apple.com/documentation/corefoundation/cfstringcompareflags/comparenonliteral
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# compareNonliteral

*Type Property*

Specifies that loose equivalence is acceptable, especially as pertains to diacritical marks.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var compareNonliteral: CFStringCompareFlags { get }
```

## Discussion

For example, “ö” represented as two distinct characters (“o” and “umlaut”) is equivalent to “ö” represented by a single character (“o-umlaut”). Note that this is not the same as diacritic insensitivity.

## See Also

### Constants

- [`compareCaseInsensitive`](comparecaseinsensitive.md) — Specifies that the comparison should ignore differences in case between alphabetical characters.
- [`compareBackwards`](comparebackwards.md) — Specifies that the comparison should start at the last elements of the entities being compared (for example, strings or arrays).
- [`compareAnchored`](compareanchored.md) — Performs searching only on characters at the beginning or end of the range.
- [`compareLocalized`](comparelocalized.md) — Specifies that the comparison should take into account differences related to locale, such as the thousands separator character.
- [`compareNumerically`](comparenumerically.md) — Specifies that represented numeric values should be used as the basis for comparison and not the actual character values.
- [`compareDiacriticInsensitive`](comparediacriticinsensitive.md) — Specifies that the comparison should ignore diacritic markers.
- [`compareWidthInsensitive`](comparewidthinsensitive.md) — Specifies that the comparison should ignore width differences.
- [`compareForcedOrdering`](compareforcedordering.md) — Specifies that the comparison is forced to return either `kCFCompareLessThan` or `kCFCompareGreaterThan` if the strings are equivalent but not strictly equal.
