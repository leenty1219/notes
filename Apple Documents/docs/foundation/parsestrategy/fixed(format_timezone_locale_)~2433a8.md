---
title: "fixed(format:timeZone:locale:)"
path: /documentation/foundation/parsestrategy/fixed(format:timezone:locale:)
url: https://developer.apple.com/documentation/foundation/parsestrategy/fixed(format:timezone:locale:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# fixed(format:timeZone:locale:)

*Type Method*

A fixed-format date parse strategy.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static func fixed(format: Date.FormatString, timeZone: TimeZone, locale: Locale? = nil) -> Self where Self == Date.ParseStrategy
```

## Parameters

- `format`: The string describing the parsing format.
- `timeZone`: The [`TimeZone`](../timezone.md) used to create the string representation of the date.
- `locale`: The [`Locale`](../locale.md) used to create the string representation of the date.

## Return Value

A strategy for parsing a date.

## See Also

### Commonly-used parsers

- [`url`](url.md) — A parse strategy for URLs.
- [`name`](name.md) — A parse strategy for person name components.
