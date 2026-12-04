---
title: "isEqual(to:)"
path: /documentation/foundation/nsstring/isequal(to:)
url: https://developer.apple.com/documentation/foundation/nsstring/isequal(to:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isEqual(to:)

*Instance Method*

Returns a Boolean value that indicates whether a given string is equal to the receiver using a literal Unicode-based comparison.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func isEqual(to aString: String) -> Bool
```

## Parameters

- `aString`: The string with which to compare the receiver.

## Return Value

[`true`](../../swift/true.md) if `aString` is equivalent to the receiver (if they have the same id or if they are `NSOrderedSame` in a literal comparison), otherwise [`false`](../../swift/false.md).

## Discussion

The comparison uses the canonical representation of strings, which for a particular string is the length of the string plus the UTF-16 code units that make up the string. When this method compares two strings, if the individual Unicodes are the same, then the strings are equal, regardless of the backing store. “Literal” when applied to string comparison means that various Unicode decomposition rules are not applied and UTF-16 code units are individually compared. So, for instance, “Ö” represented as the composed character sequence “O” (`U+004F LATIN CAPITAL LETTER O`) and a combining diaeresis “¨” (`U+0308 COMBINING DIAERESIS`) would not compare equal to “Ö” represented as a single Unicode character (`U+00D6 LATIN CAPITAL LETTER O WITH DIAERESIS`).

### Special Considerations

When you know both objects are strings, this method is a faster way to check equality than [`isEqual(_:)`](../../objectivec/nsobjectprotocol/isequal(__)~bb77a6.md).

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
- [`hash`](hash.md) — An unsigned integer that can be used as a hash table address.
- [`NSString.CompareOptions`](compareoptions.md) — These values represent the options available to many of the string classes’ search and comparison methods.
- [`NSString.EncodingConversionOptions`](encodingconversionoptions.md) — Options for converting string encodings.
