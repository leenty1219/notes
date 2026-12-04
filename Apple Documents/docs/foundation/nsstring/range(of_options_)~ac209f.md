---
title: "range(of:options:)"
path: /documentation/foundation/nsstring/range(of:options:)
url: https://developer.apple.com/documentation/foundation/nsstring/range(of:options:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# range(of:options:)

*Instance Method*

Finds and returns the range of the first occurrence of a given string within the string, subject to given options.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func range(of searchString: String, options mask: NSString.CompareOptions = []) -> NSRange
```

## Parameters

- `searchString`: The string to search for.
- `mask`: A mask specifying search options. For possible values, see [`NSString.CompareOptions`](compareoptions.md).

## Return Value

An `NSRange` structure giving the location and length in the receiver of the first occurrence of

## Discussion

`searchString`,

modulo the options in `mask`. Returns `{``NSNotFound``, 0}` if

`searchString`

is not found or is empty (`""`).

## Discussion

Invokes [`range(of:options:range:)`](range(of_options_range_)~b2c0cc.md) with the options specified by `mask` and the entire extent of the receiver as the range.

`NSString` objects are compared by checking the Unicode canonical equivalence of their code point sequences.  The length of the returned range and that of

`searchString`

may differ if equivalent composed character sequences are matched.

> **Important**
>
>  When working with text that’s presented to the user, use the [`localizedStandardRange(of:)`](localizedstandardrange(of_)~3ddc0a.md) method instead.

## See Also

### Finding Characters and Substrings

- [`contains(_:)`](contains(__)~6f3567.md) — Returns a Boolean value indicating whether the string contains a given string by performing a case-sensitive, locale-unaware search.
- [`localizedCaseInsensitiveContains(_:)`](localizedcaseinsensitivecontains(__)~e155f9.md) — Returns a Boolean value indicating whether the string contains a given string by performing a case-insensitive, locale-aware search.
- [`localizedStandardContains(_:)`](localizedstandardcontains(__)~d8ab78.md) — Returns a Boolean value indicating whether the string contains a given string by performing a case and diacritic insensitive, locale-aware search.
- [`rangeOfCharacter(from:)`](rangeofcharacter(from_)~67d40b.md) — Finds and returns the range in the string of the first character from a given character set.
- [`rangeOfCharacter(from:options:)`](rangeofcharacter(from_options_)~e04a1d.md) — Finds and returns the range in the string of the first character, using given options, from a given character set.
- [`rangeOfCharacter(from:options:range:)`](rangeofcharacter(from_options_range_)~50efd4.md) — Finds and returns the range in the string of the first character from a given character set found in a given range with given options.
- [`range(of:)`](range(of_)~b7c5c8.md) — Finds and returns the range of the first occurrence of a given string within the string.
- [`range(of:options:range:)`](range(of_options_range_)~b2c0cc.md) — Finds and returns the range of the first occurrence of a given string, within the given range of the string, subject to given options.
- [`range(of:options:range:locale:)`](range(of_options_range_locale_)~b57cef.md) — Finds and returns the range of the first occurrence of a given string within a given range of the string, subject to given options, using the specified locale, if any.
- [`localizedStandardRange(of:)`](localizedstandardrange(of_)~3ddc0a.md) — Finds and returns the range of the first occurrence of a given string within the string by performing a case and diacritic insensitive, locale-aware search.
- [`enumerateLines(_:)`](enumeratelines(__)~460a36.md) — Enumerates all the lines in the string.
- [`enumerateSubstrings(in:options:using:)`](enumeratesubstrings(in_options_using_)~bd4dda.md) — Enumerates the substrings of the specified type in the specified range of the string.
