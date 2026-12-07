---
title: "columns"
path: /documentation/corespotlight/searchresultstable/columns
url: https://developer.apple.com/documentation/corespotlight/searchresultstable/columns
kind: property
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# columns

*Instance Property*

Column definitions with name and type hint.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
let columns: [SearchResultsTable.Column]
```

## See Also

### Getting the column and row details

- [`header`](header.md) — What this table represents (e.g., “Emails per month from John”).
- [`rows`](rows.md) — Data rows — each row’s values array matches `columns` by index.
- [`SearchResultsTable.Column`](column.md)
- [`SearchResultsTable.Row`](row.md)
