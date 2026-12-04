---
title: "replacingCharacters(in:with:)"
path: /documentation/foundation/nsstring/replacingcharacters(in:with:)
url: https://developer.apple.com/documentation/foundation/nsstring/replacingcharacters(in:with:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# replacingCharacters(in:with:)

*Instance Method*

Returns a new string in which the characters in a specified range of the receiver are replaced by a given string.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func replacingCharacters(in range: NSRange, with replacement: String) -> String
```

## Parameters

- `range`: A range of characters in the receiver.
- `replacement`: The string with which to replace the characters in `range`.

## Return Value

A new string in which the characters in `range` of the receiver are replaced by `replacement`.

## See Also

### Related Documentation

- [`replacingPercentEscapes(using:)`](replacingpercentescapes(using_)~b85208.md) — Returns a new string made by replacing in the receiver all percent escapes with the matching characters as determined by a given encoding. *(deprecated)*

### Replacing Substrings

- [`replacingOccurrences(of:with:)`](replacingoccurrences(of_with_)~a13fde.md) — Returns a new string in which all occurrences of a target string in the receiver are replaced by another given string.
- [`replacingOccurrences(of:with:options:range:)`](replacingoccurrences(of_with_options_range_)~db161c.md) — Returns a new string in which all occurrences of a target string in a specified range of the receiver are replaced by another given string.
