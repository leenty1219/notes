---
title: "enumerateLines(_:)"
path: /documentation/foundation/nsstring/enumeratelines(_:)
url: https://developer.apple.com/documentation/foundation/nsstring/enumeratelines(_:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# enumerateLines(_:)

*Instance Method*

Enumerates all the lines in the string.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func enumerateLines(_ block: @escaping (String, UnsafeMutablePointer<ObjCBool>) -> Void)
```

## Parameters

- `block`: The block executed for the enumeration.

  The block takes two arguments:

  - **line**: The current line of the string being enumerated. The line contains just the contents of the line, without the line terminators. See [`getLineStart(_:end:contentsEnd:for:)`](getlinestart(__end_contentsend_for_)~ca0924.md) for a discussion of line terminators.
- **stop**: A reference to a Boolean value that the block can use to stop the enumeration by setting `*stop = YES`; it should not touch `*stop` otherwise.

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
- [`localizedStandardRange(of:)`](localizedstandardrange(of_)~3ddc0a.md) — Finds and returns the range of the first occurrence of a given string within the string by performing a case and diacritic insensitive, locale-aware search.
- [`enumerateSubstrings(in:options:using:)`](enumeratesubstrings(in_options_using_)~bd4dda.md) — Enumerates the substrings of the specified type in the specified range of the string.
