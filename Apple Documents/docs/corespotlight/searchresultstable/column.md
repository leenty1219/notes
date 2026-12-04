---
title: "SearchResultsTable.Column"
path: /documentation/corespotlight/searchresultstable/column
url: https://developer.apple.com/documentation/corespotlight/searchresultstable/column
kind: struct
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# SearchResultsTable.Column

*Structure*

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
struct Column
```

## Topics

### Initializers

- [`init(name:type:)`](column/init(name_type_)~0cf76d.md)

### Instance Properties

- [`name`](column/name.md)
- [`type`](column/type.md)

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting the column and row details

- [`header`](header.md) — What this table represents (e.g., “Emails per month from John”).
- [`columns`](columns.md) — Column definitions with name and type hint.
- [`rows`](rows.md) — Data rows — each row’s values array matches `columns` by index.
- [`SearchResultsTable.Row`](row.md)
