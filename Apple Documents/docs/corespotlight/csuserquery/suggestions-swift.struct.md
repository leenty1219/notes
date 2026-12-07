---
title: "CSUserQuery.Suggestions"
path: /documentation/corespotlight/csuserquery/suggestions-swift.struct
url: https://developer.apple.com/documentation/corespotlight/csuserquery/suggestions-swift.struct
kind: struct
module: Core Spotlight
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# CSUserQuery.Suggestions

*Structure*

An asynchronous sequence that contains the suggested completions for a search string.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
struct Suggestions
```

## Topics

### Structures

- [`CSUserQuery.Suggestions.Iterator`](suggestions-swift.struct/iterator.md)

## Relationships

### Conforms To

- [`AsyncSequence`](../../swift/asyncsequence.md) — A type that provides asynchronous, sequential, iterated access to its elements.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Executing the query automatically

- [`responses`](responses-swift.property.md) — The matching results and suggestions for the current query string.
- [`suggestions`](suggestions-swift.property.md) — An asynchronous sequence of suggested completions for the current query text.
- [`CSUserQuery.Responses`](responses-swift.struct.md) — An asynchronous sequence that contains the results and suggestions for a query string.
- [`CSUserQuery.Item`](item.md) — A search result that the query returns in a response.
- [`CSUserQuery.Suggestion`](suggestion.md) — A suggested text completion for a query’s search term.
