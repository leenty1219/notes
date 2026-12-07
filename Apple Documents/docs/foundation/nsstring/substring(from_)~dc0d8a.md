---
title: "substring(from:)"
path: /documentation/foundation/nsstring/substring(from:)
url: https://developer.apple.com/documentation/foundation/nsstring/substring(from:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# substring(from:)

*Instance Method*

Returns a new string containing the characters of the receiver from the one at a given index to the end.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func substring(from: Int) -> String
```

## Parameters

- `from`: An index. The value must lie within the bounds of the receiver, or be equal to the length of the receiver.

  Raises an [`rangeException`](../nsexceptionname/rangeexception.md) if (`anIndex` - 1) lies beyond the end of the receiver.

## Return Value

A new string containing the characters of the receiver from the one at `anIndex` to the end. If `anIndex` is equal to the length of the string, returns an empty string.

## See Also

### Dividing Strings

- [`components(separatedBy:)`](components(separatedby_)-238fy~586ca6.md) — Returns an array containing substrings from the receiver that have been divided by a given separator.
- [`components(separatedBy:)`](components(separatedby_)-27x9g~d69304.md) — Returns an array containing substrings from the receiver that have been divided by characters in a given set.
- [`trimmingCharacters(in:)`](trimmingcharacters(in_)~071af4.md) — Returns a new string made by removing from both ends of the receiver characters contained in a given character set.
- [`substring(with:)`](substring(with_)~f2ef37.md) — Returns a string object containing the characters of the receiver that lie within a given range.
- [`substring(to:)`](substring(to_)~13203e.md) — Returns a new string containing the characters of the receiver up to, but not including, the one at a given index.
