---
title: "maxSuggestionCount"
path: /documentation/corespotlight/csuserquerycontext/maxsuggestioncount
url: https://developer.apple.com/documentation/corespotlight/csuserquerycontext/maxsuggestioncount
kind: property
module: Core Spotlight
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# maxSuggestionCount

*Instance Property*

The maximum number of suggested text completions for the query to return.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
var maxSuggestionCount: Int { get set }
```

## Discussion

You might specify different limits to account for the amount of available space.

## See Also

### Configuring search options

- [`maxResultCount`](maxresultcount.md) — The maximum number of search results for the query to return.
- [`disableSemanticSearch`](disablesemanticsearch.md) — A Boolean value that indicates whether to exclude semantic-based search results from the output.
