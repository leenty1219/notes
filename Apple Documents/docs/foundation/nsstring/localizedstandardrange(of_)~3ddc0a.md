---
title: "localizedStandardRange(of:)"
path: /documentation/foundation/nsstring/localizedstandardrange(of:)
url: https://developer.apple.com/documentation/foundation/nsstring/localizedstandardrange(of:)
kind: method
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# localizedStandardRange(of:)

*Instance Method*

Finds and returns the range of the first occurrence of a given string within the string by performing a case and diacritic insensitive, locale-aware search.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func localizedStandardRange(of str: String) -> NSRange
```

## Parameters

- `str`: The string to search for. This value must not be `nil`.

## Return Value

The range of the first occurrence of `str` in the receiver. Returns `{``NSNotFound``, 0}` if `str` is not found.

## See Also

### Finding Characters and Substrings

- [`contains(_:)`](contains(__)~6f3567.md) — Returns a Boolean value indicating whether the string contains a given string by performing a case-sensitive, locale-unaware search.
- [`localizedCaseInsensitiveContains(_:)`](localizedcaseinsensitivecontains(__)~e155f9.md) — Returns a Boolean value indicating whether the string contains a given string by performing a case-insensitive, locale-aware search.
- [`localizedStandardContains(_:)`](localizedstandardcontains(__)~d8ab78.md) — Returns a Boolean value indicating whether the string contains a given string by performing a case and diacritic insensitive, locale-aware search.
- [`rangeOfCharacter(from:)`](rangeofcharacter(from_)~67d40b.md) — Finds and returns the range in the string of the first character from a given character set.
- [`rangeOfCharacter(from:options:)`](rangeofcharacter(from_options_)~e04a1d.md) — Finds and returns the range in the string of the first character, using given options, from a given character set.
- [`rangeOfCharacter(from:options:range:)`](rangeofcharacter(from_options_range_)~50efd4.md) — Finds and returns the range in the string of the first character from a given character set found in a given range with given options.
- [`range(of:)`](range(of_)~b7c5c8.md) — Finds and returns the range of the first occurrence of a given string within the string.
- [`range(of:options:)`](range(of_options_)~ac209f.md) — Finds and returns the range of the first occurrence of a given string within the string, subject to given options.
- [`range(of:options:range:)`](range(of_options_range_)~b2c0cc.md) — Finds and returns the range of the first occurrence of a given string, within the given range of the string, subject to given options.
- [`range(of:options:range:locale:)`](range(of_options_range_locale_)~b57cef.md) — Finds and returns the range of the first occurrence of a given string within a given range of the string, subject to given options, using the specified locale, if any.
- [`enumerateLines(_:)`](enumeratelines(__)~460a36.md) — Enumerates all the lines in the string.
- [`enumerateSubstrings(in:options:using:)`](enumeratesubstrings(in_options_using_)~bd4dda.md) — Enumerates the substrings of the specified type in the specified range of the string.
