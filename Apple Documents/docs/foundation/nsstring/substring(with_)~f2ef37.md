---
title: "substring(with:)"
path: /documentation/foundation/nsstring/substring(with:)
url: https://developer.apple.com/documentation/foundation/nsstring/substring(with:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# substring(with:)

*Instance Method*

Returns a string object containing the characters of the receiver that lie within a given range.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func substring(with range: NSRange) -> String
```

## Parameters

- `range`: A range. The range must not exceed the bounds of the receiver.

  Raises an [`rangeException`](../nsexceptionname/rangeexception.md) if (`aRange.location` - 1) or (`aRange.location` + `aRange.length` - 1) lies beyond the end of the receiver.

## Return Value

A string object containing the characters of the receiver that lie within `aRange`.

## Discussion

This method detects all invalid ranges (including those with negative lengths). For applications linked against macOS 10.6 and later, this error causes an exception; for applications linked against earlier releases, this error causes a warning, which is displayed just once per application execution.

## See Also

### Dividing Strings

- [`components(separatedBy:)`](components(separatedby_)-238fy~586ca6.md) — Returns an array containing substrings from the receiver that have been divided by a given separator.
- [`components(separatedBy:)`](components(separatedby_)-27x9g~d69304.md) — Returns an array containing substrings from the receiver that have been divided by characters in a given set.
- [`trimmingCharacters(in:)`](trimmingcharacters(in_)~071af4.md) — Returns a new string made by removing from both ends of the receiver characters contained in a given character set.
- [`substring(from:)`](substring(from_)~dc0d8a.md) — Returns a new string containing the characters of the receiver from the one at a given index to the end.
- [`substring(to:)`](substring(to_)~13203e.md) — Returns a new string containing the characters of the receiver up to, but not including, the one at a given index.
