---
title: "SearchResultsTable.Value"
path: /documentation/corespotlight/searchresultstable/value
url: https://developer.apple.com/documentation/corespotlight/searchresultstable/value
kind: enum
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# SearchResultsTable.Value

*Enumeration*

A cell value — typed so the host app can format, sort, or export correctly.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
enum Value
```

## Topics

### Enumeration Cases

- [`SearchResultsTable.Value.boolean(_:)`](value/boolean(__)~d7dbe8.md)
- [`SearchResultsTable.Value.date(_:)`](value/date(__)~28daff.md)
- [`SearchResultsTable.Value.double(_:)`](value/double(__)~4b2663.md)
- [`SearchResultsTable.Value.integer(_:)`](value/integer(__)~096eb1.md)
- [`SearchResultsTable.Value.none`](value/none.md)
- [`SearchResultsTable.Value.string(_:)`](value/string(__)~8c665d.md)

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting cell details

- [`SearchResultsTable.ValueType`](valuetype.md)
