---
title: "NSString.CompareOptions"
path: /documentation/foundation/nsstring/compareoptions
url: https://developer.apple.com/documentation/foundation/nsstring/compareoptions
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSString.CompareOptions

*Structure*

These values represent the options available to many of the string classes’ search and comparison methods.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct CompareOptions
```

## Overview

See [Searching, Comparing, and Sorting Strings](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Strings/Articles/SearchingStrings.html#//apple_ref/doc/uid/20000149) for details on the effects of these options.

## Topics

### Constants

- [`caseInsensitive`](compareoptions/caseinsensitive.md) — A case-insensitive search.
- [`literal`](compareoptions/literal.md) — Exact character-by-character equivalence.
- [`backwards`](compareoptions/backwards.md) — Search from end of source string.
- [`anchored`](compareoptions/anchored.md) — Search is limited to start (or end, if `NSBackwardsSearch`) of source string.
- [`numeric`](compareoptions/numeric.md) — Numbers within strings are compared using numeric value, that is, `Name2.txt` < `Name7.txt` < `Name25.txt`.
- [`diacriticInsensitive`](compareoptions/diacriticinsensitive.md) — Search ignores diacritic marks.
- [`widthInsensitive`](compareoptions/widthinsensitive.md) — Search ignores width differences in characters that have full-width and half-width forms, as occurs in East Asian character sets.
- [`forcedOrdering`](compareoptions/forcedordering.md) — Comparisons are forced to return either `NSOrderedAscending` or `NSOrderedDescending` if the strings are equivalent but not strictly equal.
- [`regularExpression`](compareoptions/regularexpression.md) — The search string is treated as an ICU-compatible regular expression. If set, no other options can apply except [`caseInsensitive`](compareoptions/caseinsensitive.md) and [`anchored`](compareoptions/anchored.md). You can use this option ...

### Initializers

- [`init(rawValue:)`](compareoptions/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Identifying and Comparing Strings

- [`caseInsensitiveCompare(_:)`](caseinsensitivecompare(__)~2b8a27.md) — Returns the result of invoking [`compare(_:options:)`](compare(__options_)~ddd727.md) with `NSCaseInsensitiveSearch` as the only option.
- [`localizedCaseInsensitiveCompare(_:)`](localizedcaseinsensitivecompare(__)~642fb4.md) — Compares the string with a given string using a case-insensitive, localized, comparison.
- [`compare(_:)`](compare(__)~fdc881.md) — Returns the result of invoking [`compare(_:options:range:)`](compare(__options_range_)~93a0eb.md) with no options and the receiver’s full extent as the range.
- [`localizedCompare(_:)`](localizedcompare(__)~e6986f.md) — Compares the string and a given string using a localized comparison.
- [`compare(_:options:)`](compare(__options_)~ddd727.md) — Compares the string with the specified string using the given options.
- [`compare(_:options:range:)`](compare(__options_range_)~93a0eb.md) — Returns the result of invoking [`compare(_:options:range:locale:)`](compare(__options_range_locale_)~997cb3.md) with a `nil` locale.
- [`compare(_:options:range:locale:)`](compare(__options_range_locale_)~997cb3.md) — Compares the string using the specified options and returns the lexical ordering for the range.
- [`localizedStandardCompare(_:)`](localizedstandardcompare(__)~64c562.md) — Compares strings as sorted by the Finder.
- [`hasPrefix(_:)`](hasprefix(__)~3fc943.md) — Returns a Boolean value that indicates whether a given string matches the beginning characters of the receiver.
- [`hasSuffix(_:)`](hassuffix(__)~e33ba2.md) — Returns a Boolean value that indicates whether a given string matches the ending characters of the receiver.
- [`isEqual(to:)`](isequal(to_)~36f94a.md) — Returns a Boolean value that indicates whether a given string is equal to the receiver using a literal Unicode-based comparison.
- [`hash`](hash.md) — An unsigned integer that can be used as a hash table address.
- [`NSString.EncodingConversionOptions`](encodingconversionoptions.md) — Options for converting string encodings.
