---
title: "stringByReplacingMatches(in:options:range:withTemplate:)"
path: /documentation/foundation/nsregularexpression/stringbyreplacingmatches(in:options:range:withtemplate:)
url: https://developer.apple.com/documentation/foundation/nsregularexpression/stringbyreplacingmatches(in:options:range:withtemplate:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# stringByReplacingMatches(in:options:range:withTemplate:)

*Instance Method*

Returns a new string containing matching regular expressions replaced with the template string.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func stringByReplacingMatches(in string: String, options: NSRegularExpression.MatchingOptions = [], range: NSRange, withTemplate templ: String) -> String
```

## Parameters

- `string`: The string to search for values within.
- `options`: The matching options to use. See [`NSRegularExpression.MatchingOptions`](matchingoptions.md) for possible values.
- `range`: The range of the string to search.
- `templ`: The substitution template used when replacing matching instances.

## Return Value

A string with matching regular expressions replaced by the template string.

## Discussion

See [Flag Options](../nsregularexpression.md#Flag-Options) for the format of `templ`.

## See Also

### Replacing Strings Using Regular Expressions

- [`replaceMatches(in:options:range:withTemplate:)`](replacematches(in_options_range_withtemplate_)~259b48.md) — Replaces regular expression matches within the mutable string using the template string.
