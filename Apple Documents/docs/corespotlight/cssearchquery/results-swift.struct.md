---
title: "CSSearchQuery.Results"
path: /documentation/corespotlight/cssearchquery/results-swift.struct
url: https://developer.apple.com/documentation/corespotlight/cssearchquery/results-swift.struct
kind: struct
module: Core Spotlight
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# CSSearchQuery.Results

*Structure*

An asynchronous sequence that contains the results that match the query string.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
struct Results
```

## Discussion

A `CSSearchQuery/Results-swift.struct` structure contains the results of a query. Fetch this structure from the [`results`](results-swift.property.md) property of your query object to execute the query automatically and begin the delivery of the results. Use each instance of the structure to get the details for a single result.

For more information about how to use this structure, see the [`results`](results-swift.property.md) property.

## Topics

### Structures

- [`CSSearchQuery.Results.Item`](results-swift.struct/item.md)
- [`CSSearchQuery.Results.Iterator`](results-swift.struct/iterator.md)

## Relationships

### Conforms To

- [`AsyncSequence`](../../swift/asyncsequence.md) — A type that provides asynchronous, sequential, iterated access to its elements.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Executing the query automatically

- [`results`](results-swift.property.md) — The results that match the current query string.
