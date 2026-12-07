---
title: "trimmingCharacters(in:)"
path: /documentation/foundation/nsstring/trimmingcharacters(in:)
url: https://developer.apple.com/documentation/foundation/nsstring/trimmingcharacters(in:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# trimmingCharacters(in:)

*Instance Method*

Returns a new string made by removing from both ends of the receiver characters contained in a given character set.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func trimmingCharacters(in set: CharacterSet) -> String
```

## Parameters

- `set`: A character set containing the characters to remove from the receiver. `set` must not be `nil`.

## Return Value

A new string made by removing from both ends of the receiver characters contained in `set`. If the receiver is composed entirely of characters from `set`, the empty string is returned.

## Discussion

Use [`whitespaces`](../nscharacterset/whitespaces.md) or [`whitespacesAndNewlines`](../nscharacterset/whitespacesandnewlines.md) to remove whitespace around strings.

## See Also

### Dividing Strings

- [`components(separatedBy:)`](components(separatedby_)-238fy~586ca6.md) — Returns an array containing substrings from the receiver that have been divided by a given separator.
- [`components(separatedBy:)`](components(separatedby_)-27x9g~d69304.md) — Returns an array containing substrings from the receiver that have been divided by characters in a given set.
- [`substring(from:)`](substring(from_)~dc0d8a.md) — Returns a new string containing the characters of the receiver from the one at a given index to the end.
- [`substring(with:)`](substring(with_)~f2ef37.md) — Returns a string object containing the characters of the receiver that lie within a given range.
- [`substring(to:)`](substring(to_)~13203e.md) — Returns a new string containing the characters of the receiver up to, but not including, the one at a given index.
