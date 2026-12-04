---
title: "SpotlightSearchTool.SearchReply.Content"
path: /documentation/corespotlight/spotlightsearchtool/searchreply/content-swift.enum
url: https://developer.apple.com/documentation/corespotlight/spotlightsearchtool/searchreply/content-swift.enum
kind: enum
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# SpotlightSearchTool.SearchReply.Content

*Enumeration*

What this set of results represents — determines display strategy.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
enum Content
```

## Topics

### Enumeration Cases

- [`SpotlightSearchTool.SearchReply.Content.count(_:)`](content-swift.enum/count(__)~6f70c6.md) — A scalar count answer (e.g., “How many emails from John?” → 47).
- [`SpotlightSearchTool.SearchReply.Content.groupedItems(_:)`](content-swift.enum/groupeditems(__)~9102b6.md) — Items partitioned by an attribute value (e.g. content type).
- [`SpotlightSearchTool.SearchReply.Content.items(_:)`](content-swift.enum/items(__)~6a5ca5.md) — Ssearch result items (emails, files, etc.) — display as a list.
- [`SpotlightSearchTool.SearchReply.Content.scoredItems(_:)`](content-swift.enum/scoreditems(__)~d9cffd.md) — Items annotated with caller-assigned relevance scores.
- [`SpotlightSearchTool.SearchReply.Content.statistic(_:)`](content-swift.enum/statistic(__)~60e233.md) — A scalar statistic (sum, average, max, min, median, stddev).
- [`SpotlightSearchTool.SearchReply.Content.table(_:)`](content-swift.enum/table(__)~2f35d2.md) — Tabulated data — rows of labeled values, suitable for a table or chart.
- [`SpotlightSearchTool.SearchReply.Content.text(_:)`](content-swift.enum/text(__)~c8c660.md) — LLM-generated text summary or analysis.

## Relationships

### Conforms To

- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting the reply details

- [`content`](content-swift.property.md) — The result content — determines what to display and how.
- [`label`](label.md) — A short, LLM-generated description of what the result represents.
- [`status`](status-swift.property.md) — An indicator of whether the current query is complete or still in progress.
- [`SpotlightSearchTool.SearchReply.Status`](status-swift.enum.md)
