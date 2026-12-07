---
title: "substring(to:)"
path: /documentation/foundation/nsstring/substring(to:)
url: https://developer.apple.com/documentation/foundation/nsstring/substring(to:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# substring(to:)

*Instance Method*

Returns a new string containing the characters of the receiver up to, but not including, the one at a given index.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func substring(to: Int) -> String
```

## Parameters

- `to`: An index. The value must lie within the bounds of the receiver, or be equal to the length of the receiver.

  Raises an [`rangeException`](../nsexceptionname/rangeexception.md) if (`anIndex` - 1) lies beyond the end of the receiver.

## Return Value

A new string containing the characters of the receiver up to, but not including, the one at `anIndex`. If `anIndex` is equal to the length of the string, returns a copy of the receiver.

## See Also

### Dividing Strings

- [`components(separatedBy:)`](components(separatedby_)-238fy~586ca6.md) — Returns an array containing substrings from the receiver that have been divided by a given separator.
- [`components(separatedBy:)`](components(separatedby_)-27x9g~d69304.md) — Returns an array containing substrings from the receiver that have been divided by characters in a given set.
- [`trimmingCharacters(in:)`](trimmingcharacters(in_)~071af4.md) — Returns a new string made by removing from both ends of the receiver characters contained in a given character set.
- [`substring(from:)`](substring(from_)~dc0d8a.md) — Returns a new string containing the characters of the receiver from the one at a given index to the end.
- [`substring(with:)`](substring(with_)~f2ef37.md) — Returns a string object containing the characters of the receiver that lie within a given range.
