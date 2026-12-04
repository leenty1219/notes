---
title: "compareAnchored"
path: /documentation/corefoundation/cfstringcompareflags/compareanchored
url: https://developer.apple.com/documentation/corefoundation/cfstringcompareflags/compareanchored
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# compareAnchored

*Type Property*

Performs searching only on characters at the beginning or end of the range.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var compareAnchored: CFStringCompareFlags { get }
```

## Discussion

No match at the beginning or end means nothing is found, even if a matching sequence of characters occurs elsewhere in the string.

## See Also

### Constants

- [`compareCaseInsensitive`](comparecaseinsensitive.md) — Specifies that the comparison should ignore differences in case between alphabetical characters.
- [`compareBackwards`](comparebackwards.md) — Specifies that the comparison should start at the last elements of the entities being compared (for example, strings or arrays).
- [`compareNonliteral`](comparenonliteral.md) — Specifies that loose equivalence is acceptable, especially as pertains to diacritical marks.
- [`compareLocalized`](comparelocalized.md) — Specifies that the comparison should take into account differences related to locale, such as the thousands separator character.
- [`compareNumerically`](comparenumerically.md) — Specifies that represented numeric values should be used as the basis for comparison and not the actual character values.
- [`compareDiacriticInsensitive`](comparediacriticinsensitive.md) — Specifies that the comparison should ignore diacritic markers.
- [`compareWidthInsensitive`](comparewidthinsensitive.md) — Specifies that the comparison should ignore width differences.
- [`compareForcedOrdering`](compareforcedordering.md) — Specifies that the comparison is forced to return either `kCFCompareLessThan` or `kCFCompareGreaterThan` if the strings are equivalent but not strictly equal.
