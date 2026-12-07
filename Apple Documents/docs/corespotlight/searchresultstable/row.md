---
title: "SearchResultsTable.Row"
path: /documentation/corespotlight/searchresultstable/row
url: https://developer.apple.com/documentation/corespotlight/searchresultstable/row
kind: struct
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# SearchResultsTable.Row

*Structure*

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
struct Row
```

## Topics

### Initializers

- [`init(values:)`](row/init(values_)~f07d0c.md)

### Instance Properties

- [`values`](row/values.md)

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting the column and row details

- [`header`](header.md) — What this table represents (e.g., “Emails per month from John”).
- [`columns`](columns.md) — Column definitions with name and type hint.
- [`rows`](rows.md) — Data rows — each row’s values array matches `columns` by index.
- [`SearchResultsTable.Column`](column.md)
