---
title: "caseInsensitiveCompare(_:)"
path: /documentation/foundation/nsstring/caseinsensitivecompare(_:)
url: https://developer.apple.com/documentation/foundation/nsstring/caseinsensitivecompare(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# caseInsensitiveCompare(_:)

*Instance Method*

Returns the result of invoking [`compare(_:options:)`](compare(__options_)~ddd727.md) with `NSCaseInsensitiveSearch` as the only option.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func caseInsensitiveCompare(_ string: String) -> ComparisonResult
```

## Parameters

- `string`: The string with which to compare the receiver.

## Return Value

Returns an [`ComparisonResult`](../comparisonresult.md) value that indicates the lexical ordering. [`ComparisonResult.orderedAscending`](../comparisonresult/orderedascending.md) the receiver precedes `aString` in lexical ordering, [`ComparisonResult.orderedSame`](../comparisonresult/orderedsame.md) the receiver and `aString` are equivalent in lexical value, and [`ComparisonResult.orderedDescending`](../comparisonresult/ordereddescending.md) if the receiver follows `aString`.

## Discussion

This method is the equivalent of invoking [`compare(_:options:)`](compare(__options_)~ddd727.md) with [`caseInsensitive`](compareoptions/caseinsensitive.md) as the only option.

> **Important**
>
>  When working with text that’s presented to the user, use the [`localizedCaseInsensitiveCompare(_:)`](localizedcaseinsensitivecompare(__)~642fb4.md) method instead.

## See Also

### Identifying and Comparing Strings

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
- [`NSString.CompareOptions`](compareoptions.md) — These values represent the options available to many of the string classes’ search and comparison methods.
- [`NSString.EncodingConversionOptions`](encodingconversionoptions.md) — Options for converting string encodings.
