---
title: "CSUserQuery.Item"
path: /documentation/corespotlight/csuserquery/item
url: https://developer.apple.com/documentation/corespotlight/csuserquery/item
kind: struct
module: Core Spotlight
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# CSUserQuery.Item

*Structure*

A search result that the query returns in a response.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
struct Item
```

## Topics

### Instance Properties

- [`item`](item/item.md)

## Relationships

### Conforms To

- [`Comparable`](../../swift/comparable.md) — A type that can be compared using the relational operators `<`, `<=`, `>=`, and `>`.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Identifiable`](../../swift/identifiable.md) — A class of types whose instances hold the value of an entity with stable identity.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Executing the query automatically

- [`responses`](responses-swift.property.md) — The matching results and suggestions for the current query string.
- [`suggestions`](suggestions-swift.property.md) — An asynchronous sequence of suggested completions for the current query text.
- [`CSUserQuery.Responses`](responses-swift.struct.md) — An asynchronous sequence that contains the results and suggestions for a query string.
- [`CSUserQuery.Suggestions`](suggestions-swift.struct.md) — An asynchronous sequence that contains the suggested completions for a search string.
- [`CSUserQuery.Suggestion`](suggestion.md) — A suggested text completion for a query’s search term.
