---
title: "numberOfMatches(in:options:range:)"
path: /documentation/foundation/nsregularexpression/numberofmatches(in:options:range:)
url: https://developer.apple.com/documentation/foundation/nsregularexpression/numberofmatches(in:options:range:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# numberOfMatches(in:options:range:)

*Instance Method*

Returns the number of matches of the regular expression within the specified range of the string.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func numberOfMatches(in string: String, options: NSRegularExpression.MatchingOptions = [], range: NSRange) -> Int
```

## Parameters

- `string`: The string to search.
- `options`: The matching options to use. See [`NSRegularExpression.MatchingOptions`](matchingoptions.md) for possible values.
- `range`: The range of the string to search.

## Return Value

The number of matches of the regular expression.

## Discussion

This is a convenience method that calls [`enumerateMatches(in:options:range:using:)`](enumeratematches(in_options_range_using_)~a0ee78.md).

## See Also

### Searching Strings Using Regular Expressions

- [`enumerateMatches(in:options:range:using:)`](enumeratematches(in_options_range_using_)~a0ee78.md) — Enumerates the string allowing the Block to handle each regular expression match.
- [`matches(in:options:range:)`](matches(in_options_range_)~979e73.md) — Returns an array containing all the matches of the regular expression in the string.
- [`firstMatch(in:options:range:)`](firstmatch(in_options_range_)~46a821.md) — Returns the first match of the regular expression within the specified range of the string.
- [`rangeOfFirstMatch(in:options:range:)`](rangeoffirstmatch(in_options_range_)~323fc5.md) — Returns the range of the first match of the regular expression within the specified range of the string.
