---
title: "foundSuggestionCount"
path: /documentation/corespotlight/csuserquery/foundsuggestioncount
url: https://developer.apple.com/documentation/corespotlight/csuserquery/foundsuggestioncount
kind: property
module: Core Spotlight
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# foundSuggestionCount

*Instance Property*

The number of suggested items the query found so far.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
var foundSuggestionCount: Int { get }
```

## Discussion

As the query runs, it updates the value in this property to reflect the total number of suggestions.

## See Also

### Executing the query with handler blocks

- [`start()`](start().md) — Starts searching the index for items that match the current query string and parameters.
- [`cancel()`](cancel().md) — Cancels the current query operation.
- [`foundSuggestionsHandler`](foundsuggestionshandler.md) — The block to execute when the query delivers a new batch of suggested items.
