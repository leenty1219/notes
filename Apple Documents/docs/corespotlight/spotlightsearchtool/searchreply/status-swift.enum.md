---
title: "SpotlightSearchTool.SearchReply.Status"
path: /documentation/corespotlight/spotlightsearchtool/searchreply/status-swift.enum
url: https://developer.apple.com/documentation/corespotlight/spotlightsearchtool/searchreply/status-swift.enum
kind: enum
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# SpotlightSearchTool.SearchReply.Status

*Enumeration*

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
enum Status
```

## Topics

### Enumeration Cases

- [`SpotlightSearchTool.SearchReply.Status.complete`](status-swift.enum/complete.md) — This is the final set of results for this `queryToken`.
- [`SpotlightSearchTool.SearchReply.Status.partial`](status-swift.enum/partial.md) — More results may be yielded for this `queryToken`.

## Relationships

### Conforms To

- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting the reply details

- [`content`](content-swift.property.md) — The result content — determines what to display and how.
- [`label`](label.md) — A short, LLM-generated description of what the result represents.
- [`status`](status-swift.property.md) — An indicator of whether the current query is complete or still in progress.
- [`SpotlightSearchTool.SearchReply.Content`](content-swift.enum.md) — What this set of results represents — determines display strategy.
