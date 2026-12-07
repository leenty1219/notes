---
title: "components(separatedBy:)"
path: /documentation/foundation/nsstring/components(separatedby:)-27x9g
url: https://developer.apple.com/documentation/foundation/nsstring/components(separatedby:)-27x9g
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# components(separatedBy:)

*Instance Method*

Returns an array containing substrings from the receiver that have been divided by characters in a given set.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func components(separatedBy separator: CharacterSet) -> [String]
```

## Parameters

- `separator`: A character set containing the characters to use to split the receiver. Must not be `nil`.

## Return Value

An `NSArray` object containing substrings from the receiver that have been divided by characters in `separator`.

## Discussion

The substrings in the array appear in the order they did in the receiver. Adjacent occurrences of the separator characters produce empty strings in the result. Similarly, if the string begins or ends with separator characters, the first or last substring, respectively, is empty.

## See Also

### Dividing Strings

- [`components(separatedBy:)`](components(separatedby_)-238fy~586ca6.md) — Returns an array containing substrings from the receiver that have been divided by a given separator.
- [`trimmingCharacters(in:)`](trimmingcharacters(in_)~071af4.md) — Returns a new string made by removing from both ends of the receiver characters contained in a given character set.
- [`substring(from:)`](substring(from_)~dc0d8a.md) — Returns a new string containing the characters of the receiver from the one at a given index to the end.
- [`substring(with:)`](substring(with_)~f2ef37.md) — Returns a string object containing the characters of the receiver that lie within a given range.
- [`substring(to:)`](substring(to_)~13203e.md) — Returns a new string containing the characters of the receiver up to, but not including, the one at a given index.
