---
title: "CFStringCompareFlags"
path: /documentation/corefoundation/cfstringcompareflags
url: https://developer.apple.com/documentation/corefoundation/cfstringcompareflags
kind: struct
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFStringCompareFlags

*Structure*

A [`CFOptionFlags`](cfoptionflags.md) type for specifying options for string comparison .

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CFStringCompareFlags
```

## Overview

See [String Comparison Flags](string-comparison-flags.md) for values.

## Topics

### Initializers

- [`init(rawValue:)`](cfstringcompareflags/init(rawvalue_)~856649.md)

### Type Properties

- [`compareAnchored`](cfstringcompareflags/compareanchored.md) — Performs searching only on characters at the beginning or end of the range.
- [`compareBackwards`](cfstringcompareflags/comparebackwards.md) — Specifies that the comparison should start at the last elements of the entities being compared (for example, strings or arrays).
- [`compareCaseInsensitive`](cfstringcompareflags/comparecaseinsensitive.md) — Specifies that the comparison should ignore differences in case between alphabetical characters.
- [`compareDiacriticInsensitive`](cfstringcompareflags/comparediacriticinsensitive.md) — Specifies that the comparison should ignore diacritic markers.
- [`compareForcedOrdering`](cfstringcompareflags/compareforcedordering.md) — Specifies that the comparison is forced to return either `kCFCompareLessThan` or `kCFCompareGreaterThan` if the strings are equivalent but not strictly equal.
- [`compareLocalized`](cfstringcompareflags/comparelocalized.md) — Specifies that the comparison should take into account differences related to locale, such as the thousands separator character.
- [`compareNonliteral`](cfstringcompareflags/comparenonliteral.md) — Specifies that loose equivalence is acceptable, especially as pertains to diacritical marks.
- [`compareNumerically`](cfstringcompareflags/comparenumerically.md) — Specifies that represented numeric values should be used as the basis for comparison and not the actual character values.
- [`compareWidthInsensitive`](cfstringcompareflags/comparewidthinsensitive.md) — Specifies that the comparison should ignore width differences.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Data Types

- [`CFStringEncoding`](cfstringencoding.md) — An integer type for constants used to specify supported string encodings in various CFString functions.
- [`CFStringEncodings`](cfstringencodings.md) — Index type for constants used to specify external string encodings.
- [`CFStringInlineBuffer`](cfstringinlinebuffer.md) — Defines the buffer and related fields used for in-line buffer access of characters in CFString objects.
