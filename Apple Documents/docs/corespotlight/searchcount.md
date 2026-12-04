---
title: "SearchCount"
path: /documentation/corespotlight/searchcount
url: https://developer.apple.com/documentation/corespotlight/searchcount
kind: struct
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# SearchCount

*Structure*

A scalar count result (e.g., “47 emails from John”).

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
struct SearchCount
```

## Topics

### Creating the search count

- [`init(value:header:)`](searchcount/init(value_header_)~09fe98.md)

### Getting the counted information

- [`header`](searchcount/header.md) — A short description of what was counted (e.g., “Emails from John since 2003”).
- [`value`](searchcount/value.md) — The count value.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Search results

- [`SearchResultsTable`](searchresultstable.md) — Tabulated result data — rows with typed columns for display or spreadsheet export.
- [`SearchStatistic`](searchstatistic.md) — A scalar statistic derived from search results (sum, average, max, min, median, stddev).
- [`SearchTextResult`](searchtextresult.md) — LLM-generated text summary or analysis from a pipeline stage.
