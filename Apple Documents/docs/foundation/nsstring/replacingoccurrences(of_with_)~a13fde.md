---
title: "replacingOccurrences(of:with:)"
path: /documentation/foundation/nsstring/replacingoccurrences(of:with:)
url: https://developer.apple.com/documentation/foundation/nsstring/replacingoccurrences(of:with:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# replacingOccurrences(of:with:)

*Instance Method*

Returns a new string in which all occurrences of a target string in the receiver are replaced by another given string.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func replacingOccurrences(of target: String, with replacement: String) -> String
```

## Parameters

- `target`: The string to replace.
- `replacement`: The string with which to replace `target`.

## Return Value

A new string in which all occurrences of `target` in the receiver are replaced by `replacement`.

## Discussion

Invokes [`replacingOccurrences(of:with:options:range:)`](replacingoccurrences(of_with_options_range_)~db161c.md)with `0` options and range of the whole string.

## See Also

### Related Documentation

- [`replacingPercentEscapes(using:)`](replacingpercentescapes(using_)~b85208.md) — Returns a new string made by replacing in the receiver all percent escapes with the matching characters as determined by a given encoding. *(deprecated)*

### Replacing Substrings

- [`replacingOccurrences(of:with:options:range:)`](replacingoccurrences(of_with_options_range_)~db161c.md) — Returns a new string in which all occurrences of a target string in a specified range of the receiver are replaced by another given string.
- [`replacingCharacters(in:with:)`](replacingcharacters(in_with_)~14d1d7.md) — Returns a new string in which the characters in a specified range of the receiver are replaced by a given string.
