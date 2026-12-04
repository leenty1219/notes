---
title: "components(separatedBy:)"
path: /documentation/foundation/nsstring/components(separatedby:)-238fy
url: https://developer.apple.com/documentation/foundation/nsstring/components(separatedby:)-238fy
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# components(separatedBy:)

*Instance Method*

Returns an array containing substrings from the receiver that have been divided by a given separator.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func components(separatedBy separator: String) -> [String]
```

## Parameters

- `separator`: The separator string.

## Return Value

An `NSArray` object containing substrings from the receiver that have been divided by `separator`.

## Discussion

The substrings in the array appear in the order they did in the receiver. Adjacent occurrences of the separator string produce empty strings in the result. Similarly, if the string begins or ends with the separator, the first or last substring, respectively, is empty. For example, this code fragment:

```objc
NSString *list = @"Karin, Carrie, David";
NSArray *listItems = [list componentsSeparatedByString:@", "];
```

produces the array `@[@"Karin", @"Carrie", @"David"]`.

If `list` begins with a comma and space—for example, `@", Norman, Stanley, Fletcher"`—the array has these contents: `@[@"", @"Norman", @"Stanley", @"Fletcher"]`.

If `list` has no separators—for example, `@"Karin"`—the array contains the string itself, in this case `@[@"Karin"]`.

## See Also

### Related Documentation

- [`pathComponents`](pathcomponents.md) — The file-system path components of the receiver.
- [`componentsJoined(by:)`](../nsarray/componentsjoined(by_)~8d3896.md) — Constructs and returns an `NSString` object that is the result of interposing a given separator between the elements of the array.

### Dividing Strings

- [`components(separatedBy:)`](components(separatedby_)-27x9g~d69304.md) — Returns an array containing substrings from the receiver that have been divided by characters in a given set.
- [`trimmingCharacters(in:)`](trimmingcharacters(in_)~071af4.md) — Returns a new string made by removing from both ends of the receiver characters contained in a given character set.
- [`substring(from:)`](substring(from_)~dc0d8a.md) — Returns a new string containing the characters of the receiver from the one at a given index to the end.
- [`substring(with:)`](substring(with_)~f2ef37.md) — Returns a string object containing the characters of the receiver that lie within a given range.
- [`substring(to:)`](substring(to_)~13203e.md) — Returns a new string containing the characters of the receiver up to, but not including, the one at a given index.
