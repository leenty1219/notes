---
title: "maxResultCount"
path: /documentation/corespotlight/csuserquerycontext/maxresultcount
url: https://developer.apple.com/documentation/corespotlight/csuserquerycontext/maxresultcount
kind: property
module: Core Spotlight
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# maxResultCount

*Instance Property*

The maximum number of search results for the query to return.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
var maxResultCount: Int { get set }
```

## Discussion

Spotlight returns all results that it finds by default. Set a maximum limit to terminate the search early, which can improve performance.

## See Also

### Configuring search options

- [`maxSuggestionCount`](maxsuggestioncount.md) — The maximum number of suggested text completions for the query to return.
- [`disableSemanticSearch`](disablesemanticsearch.md) — A Boolean value that indicates whether to exclude semantic-based search results from the output.
