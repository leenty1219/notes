---
title: "SearchStatistic"
path: /documentation/corespotlight/searchstatistic
url: https://developer.apple.com/documentation/corespotlight/searchstatistic
kind: struct
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# SearchStatistic

*Structure*

A scalar statistic derived from search results (sum, average, max, min, median, stddev).

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
struct SearchStatistic
```

## Topics

### Creating a search statistic

- [`init(name:value:header:)`](searchstatistic/init(name_value_header_)~06e0b7.md)

### Getting the statistic details

- [`name`](searchstatistic/name.md) — The statistic name (e.g., “average”, “max”, “total”).
- [`header`](searchstatistic/header.md) — A short description of what was computed (e.g., “Average file size”).
- [`value`](searchstatistic/value.md) — The computed value.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Search results

- [`SearchCount`](searchcount.md) — A scalar count result (e.g., “47 emails from John”).
- [`SearchResultsTable`](searchresultstable.md) — Tabulated result data — rows with typed columns for display or spreadsheet export.
- [`SearchTextResult`](searchtextresult.md) — LLM-generated text summary or analysis from a pipeline stage.
