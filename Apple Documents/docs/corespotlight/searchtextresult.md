---
title: "SearchTextResult"
path: /documentation/corespotlight/searchtextresult
url: https://developer.apple.com/documentation/corespotlight/searchtextresult
kind: struct
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# SearchTextResult

*Structure*

LLM-generated text summary or analysis from a pipeline stage.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
struct SearchTextResult
```

## Topics

### Creating a text result

- [`init(body:header:)`](searchtextresult/init(body_header_)~c07c79.md)

### Getting the result details

- [`header`](searchtextresult/header.md) — A short description of what this text represents.
- [`body`](searchtextresult/body.md) — The text body.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Search results

- [`SearchCount`](searchcount.md) — A scalar count result (e.g., “47 emails from John”).
- [`SearchResultsTable`](searchresultstable.md) — Tabulated result data — rows with typed columns for display or spreadsheet export.
- [`SearchStatistic`](searchstatistic.md) — A scalar statistic derived from search results (sum, average, max, min, median, stddev).
