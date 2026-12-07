---
title: "SearchResultsTable"
path: /documentation/corespotlight/searchresultstable
url: https://developer.apple.com/documentation/corespotlight/searchresultstable
kind: struct
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# SearchResultsTable

*Structure*

Tabulated result data — rows with typed columns for display or spreadsheet export.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
struct SearchResultsTable
```

## Topics

### Creating the search count

- [`init(header:columns:rows:)`](searchresultstable/init(header_columns_rows_)~3d93e3.md)

### Getting the column and row details

- [`header`](searchresultstable/header.md) — What this table represents (e.g., “Emails per month from John”).
- [`columns`](searchresultstable/columns.md) — Column definitions with name and type hint.
- [`rows`](searchresultstable/rows.md) — Data rows — each row’s values array matches `columns` by index.
- [`SearchResultsTable.Column`](searchresultstable/column.md)
- [`SearchResultsTable.Row`](searchresultstable/row.md)

### Getting cell details

- [`SearchResultsTable.Value`](searchresultstable/value.md) — A cell value — typed so the host app can format, sort, or export correctly.
- [`SearchResultsTable.ValueType`](searchresultstable/valuetype.md)

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Search results

- [`SearchCount`](searchcount.md) — A scalar count result (e.g., “47 emails from John”).
- [`SearchStatistic`](searchstatistic.md) — A scalar statistic derived from search results (sum, average, max, min, median, stddev).
- [`SearchTextResult`](searchtextresult.md) — LLM-generated text summary or analysis from a pipeline stage.
