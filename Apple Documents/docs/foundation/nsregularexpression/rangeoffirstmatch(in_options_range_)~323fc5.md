---
title: "rangeOfFirstMatch(in:options:range:)"
path: /documentation/foundation/nsregularexpression/rangeoffirstmatch(in:options:range:)
url: https://developer.apple.com/documentation/foundation/nsregularexpression/rangeoffirstmatch(in:options:range:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# rangeOfFirstMatch(in:options:range:)

*Instance Method*

Returns the range of the first match of the regular expression within the specified range of the string.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func rangeOfFirstMatch(in string: String, options: NSRegularExpression.MatchingOptions = [], range: NSRange) -> NSRange
```

## Parameters

- `string`: The string to search.
- `options`: The matching options to use. See [`NSRegularExpression.MatchingOptions`](matchingoptions.md) for possible values.
- `range`: The range of the string to search.

## Return Value

The range of the first match. Returns `{NSNotFound, 0}` if no match is found.

## Discussion

This is a convenience method that calls [`enumerateMatches(in:options:range:using:)`](enumeratematches(in_options_range_using_)~a0ee78.md).

## See Also

### Searching Strings Using Regular Expressions

- [`numberOfMatches(in:options:range:)`](numberofmatches(in_options_range_)~ff4060.md) — Returns the number of matches of the regular expression within the specified range of the string.
- [`enumerateMatches(in:options:range:using:)`](enumeratematches(in_options_range_using_)~a0ee78.md) — Enumerates the string allowing the Block to handle each regular expression match.
- [`matches(in:options:range:)`](matches(in_options_range_)~979e73.md) — Returns an array containing all the matches of the regular expression in the string.
- [`firstMatch(in:options:range:)`](firstmatch(in_options_range_)~46a821.md) — Returns the first match of the regular expression within the specified range of the string.
