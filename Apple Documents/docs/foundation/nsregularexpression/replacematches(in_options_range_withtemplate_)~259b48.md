---
title: "replaceMatches(in:options:range:withTemplate:)"
path: /documentation/foundation/nsregularexpression/replacematches(in:options:range:withtemplate:)
url: https://developer.apple.com/documentation/foundation/nsregularexpression/replacematches(in:options:range:withtemplate:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# replaceMatches(in:options:range:withTemplate:)

*Instance Method*

Replaces regular expression matches within the mutable string using the template string.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func replaceMatches(in string: NSMutableString, options: NSRegularExpression.MatchingOptions = [], range: NSRange, withTemplate templ: String) -> Int
```

## Parameters

- `string`: The mutable string to search and replace values within.
- `options`: The matching options to use. See [`NSRegularExpression.MatchingOptions`](matchingoptions.md) for possible values.
- `range`: The range of the string to search.
- `templ`: The substitution template used when replacing matching instances.

## Return Value

The number of matches.

## Discussion

See [Flag Options](../nsregularexpression.md#Flag-Options) for the format of `templ`.

## See Also

### Replacing Strings Using Regular Expressions

- [`stringByReplacingMatches(in:options:range:withTemplate:)`](stringbyreplacingmatches(in_options_range_withtemplate_)~fdfd31.md) — Returns a new string containing matching regular expressions replaced with the template string.
