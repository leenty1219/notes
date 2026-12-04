---
title: "disableSemanticSearch"
path: /documentation/corespotlight/csuserquerycontext/disablesemanticsearch
url: https://developer.apple.com/documentation/corespotlight/csuserquerycontext/disablesemanticsearch
kind: property
module: Core Spotlight
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# disableSemanticSearch

*Instance Property*

A Boolean value that indicates whether to exclude semantic-based search results from the output.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
var disableSemanticSearch: Bool { get set }
```

## Discussion

Semantic searching finds matches that are related to the original term, but not necessarily a lexical match. For example, a search for the string “Sun and Moon” might also return a result with a title like “Sol and Luna”. The default value of this property is `false`, which enables the delivery of semantic search results.

You might set this property to `true` when you want to perform only a lexical match. For example, you might disable semantic search when looking for a proper name.

## See Also

### Configuring search options

- [`maxResultCount`](maxresultcount.md) — The maximum number of search results for the query to return.
- [`maxSuggestionCount`](maxsuggestioncount.md) — The maximum number of suggested text completions for the query to return.
