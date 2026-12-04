---
title: "rows"
path: /documentation/corespotlight/searchresultstable/rows
url: https://developer.apple.com/documentation/corespotlight/searchresultstable/rows
kind: property
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# rows

*Instance Property*

Data rows — each row’s values array matches `columns` by index.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
let rows: [SearchResultsTable.Row]
```

## See Also

### Getting the column and row details

- [`header`](header.md) — What this table represents (e.g., “Emails per month from John”).
- [`columns`](columns.md) — Column definitions with name and type hint.
- [`SearchResultsTable.Column`](column.md)
- [`SearchResultsTable.Row`](row.md)
