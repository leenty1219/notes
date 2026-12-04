---
title: "rangeOfCharacter(from:options:)"
path: /documentation/foundation/nsstring/rangeofcharacter(from:options:)
url: https://developer.apple.com/documentation/foundation/nsstring/rangeofcharacter(from:options:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# rangeOfCharacter(from:options:)

*Instance Method*

Finds and returns the range in the string of the first character, using given options, from a given character set.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func rangeOfCharacter(from searchSet: CharacterSet, options mask: NSString.CompareOptions = []) -> NSRange
```

## Parameters

- `searchSet`: A character set. This value must not be `nil`.

  Raises an `NSInvalidArgumentException` if `aSet` is `nil`.
- `mask`: A mask specifying search options. The following options may be specified by combining them with the C bitwise `OR` operator: [`anchored`](compareoptions/anchored.md), [`backwards`](compareoptions/backwards.md).

## Return Value

The range in the receiver of the first character found from `aSet`. Returns a range of `{``NSNotFound``, 0}` if none of the characters in `aSet` are found.

## Discussion

Invokes [`rangeOfCharacter(from:options:range:)`](rangeofcharacter(from_options_range_)~50efd4.md) with `mask` for the options and the entire extent of the receiver for the range.

## See Also

### Finding Characters and Substrings

- [`contains(_:)`](contains(__)~6f3567.md) — Returns a Boolean value indicating whether the string contains a given string by performing a case-sensitive, locale-unaware search.
- [`localizedCaseInsensitiveContains(_:)`](localizedcaseinsensitivecontains(__)~e155f9.md) — Returns a Boolean value indicating whether the string contains a given string by performing a case-insensitive, locale-aware search.
- [`localizedStandardContains(_:)`](localizedstandardcontains(__)~d8ab78.md) — Returns a Boolean value indicating whether the string contains a given string by performing a case and diacritic insensitive, locale-aware search.
- [`rangeOfCharacter(from:)`](rangeofcharacter(from_)~67d40b.md) — Finds and returns the range in the string of the first character from a given character set.
- [`rangeOfCharacter(from:options:range:)`](rangeofcharacter(from_options_range_)~50efd4.md) — Finds and returns the range in the string of the first character from a given character set found in a given range with given options.
- [`range(of:)`](range(of_)~b7c5c8.md) — Finds and returns the range of the first occurrence of a given string within the string.
- [`range(of:options:)`](range(of_options_)~ac209f.md) — Finds and returns the range of the first occurrence of a given string within the string, subject to given options.
- [`range(of:options:range:)`](range(of_options_range_)~b2c0cc.md) — Finds and returns the range of the first occurrence of a given string, within the given range of the string, subject to given options.
- [`range(of:options:range:locale:)`](range(of_options_range_locale_)~b57cef.md) — Finds and returns the range of the first occurrence of a given string within a given range of the string, subject to given options, using the specified locale, if any.
- [`localizedStandardRange(of:)`](localizedstandardrange(of_)~3ddc0a.md) — Finds and returns the range of the first occurrence of a given string within the string by performing a case and diacritic insensitive, locale-aware search.
- [`enumerateLines(_:)`](enumeratelines(__)~460a36.md) — Enumerates all the lines in the string.
- [`enumerateSubstrings(in:options:using:)`](enumeratesubstrings(in_options_using_)~bd4dda.md) — Enumerates the substrings of the specified type in the specified range of the string.
