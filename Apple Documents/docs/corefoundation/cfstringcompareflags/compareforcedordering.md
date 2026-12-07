---
title: "compareForcedOrdering"
path: /documentation/corefoundation/cfstringcompareflags/compareforcedordering
url: https://developer.apple.com/documentation/corefoundation/cfstringcompareflags/compareforcedordering
kind: property
module: Core Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# compareForcedOrdering

*Type Property*

Specifies that the comparison is forced to return either `kCFCompareLessThan` or `kCFCompareGreaterThan` if the strings are equivalent but not strictly equal.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var compareForcedOrdering: CFStringCompareFlags { get }
```

## Discussion

You use this option for stability when sorting (for example, with `kCFCompareCaseInsensitive` specified “aaa” is greater than “AAA”).

## See Also

### Constants

- [`compareCaseInsensitive`](comparecaseinsensitive.md) — Specifies that the comparison should ignore differences in case between alphabetical characters.
- [`compareBackwards`](comparebackwards.md) — Specifies that the comparison should start at the last elements of the entities being compared (for example, strings or arrays).
- [`compareAnchored`](compareanchored.md) — Performs searching only on characters at the beginning or end of the range.
- [`compareNonliteral`](comparenonliteral.md) — Specifies that loose equivalence is acceptable, especially as pertains to diacritical marks.
- [`compareLocalized`](comparelocalized.md) — Specifies that the comparison should take into account differences related to locale, such as the thousands separator character.
- [`compareNumerically`](comparenumerically.md) — Specifies that represented numeric values should be used as the basis for comparison and not the actual character values.
- [`compareDiacriticInsensitive`](comparediacriticinsensitive.md) — Specifies that the comparison should ignore diacritic markers.
- [`compareWidthInsensitive`](comparewidthinsensitive.md) — Specifies that the comparison should ignore width differences.
