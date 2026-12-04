---
title: "compareNumerically"
path: /documentation/corefoundation/cfstringcompareflags/comparenumerically
url: https://developer.apple.com/documentation/corefoundation/cfstringcompareflags/comparenumerically
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# compareNumerically

*Type Property*

Specifies that represented numeric values should be used as the basis for comparison and not the actual character values.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var compareNumerically: CFStringCompareFlags { get }
```

## Discussion

For example, “version 2” is less than “version 10”.

This comparison does not work if `kCFCompareLocalized` is specified on systems before OS X v10.3.

## See Also

### Constants

- [`compareCaseInsensitive`](comparecaseinsensitive.md) — Specifies that the comparison should ignore differences in case between alphabetical characters.
- [`compareBackwards`](comparebackwards.md) — Specifies that the comparison should start at the last elements of the entities being compared (for example, strings or arrays).
- [`compareAnchored`](compareanchored.md) — Performs searching only on characters at the beginning or end of the range.
- [`compareNonliteral`](comparenonliteral.md) — Specifies that loose equivalence is acceptable, especially as pertains to diacritical marks.
- [`compareLocalized`](comparelocalized.md) — Specifies that the comparison should take into account differences related to locale, such as the thousands separator character.
- [`compareDiacriticInsensitive`](comparediacriticinsensitive.md) — Specifies that the comparison should ignore diacritic markers.
- [`compareWidthInsensitive`](comparewidthinsensitive.md) — Specifies that the comparison should ignore width differences.
- [`compareForcedOrdering`](compareforcedordering.md) — Specifies that the comparison is forced to return either `kCFCompareLessThan` or `kCFCompareGreaterThan` if the strings are equivalent but not strictly equal.
