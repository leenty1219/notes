---
title: "replaceCharacters(in:with:)"
path: /documentation/foundation/nsmutablestring/replacecharacters(in:with:)
url: https://developer.apple.com/documentation/foundation/nsmutablestring/replacecharacters(in:with:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# replaceCharacters(in:with:)

*Instance Method*

Replaces the characters from `range` with those in `aString`.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func replaceCharacters(in range: NSRange, with aString: String)
```

## Parameters

- `range`: The range of characters to replace. `range` must not exceed the bounds of the receiver.

  > **Important**
>
>  Raises an `NSRangeException` if any part of `range` lies beyond the end of the receiver.
- `aString`: The string with which to replace the characters in `range`. `aString` must not be `nil`.

## Discussion

This method treats the length of the string as a valid range value that returns an empty string.

## See Also

### Modifying a String

- [`append(_:)`](append(__)~1fd0af.md) — Adds to the end of the receiver the characters of a given string.
- [`applyTransform(_:reverse:range:updatedRange:)`](applytransform(__reverse_range_updatedrange_)~6937df.md) — Transliterates the receiver by applying a specified ICU string transform.
- [`deleteCharacters(in:)`](deletecharacters(in_)~d79d0a.md) — Removes from the receiver the characters in a given range.
- [`insert(_:at:)`](insert(__at_)~2422c5.md) — Inserts into the receiver the characters of a given string at a given location.
- [`replaceOccurrences(of:with:options:range:)`](replaceoccurrences(of_with_options_range_)~36cecb.md) — Replaces all occurrences of a given string in a given range with another given string, returning the number of replacements.
- [`setString(_:)`](setstring(__)~2de5d8.md) — Replaces the characters of the receiver with those in a given string.
