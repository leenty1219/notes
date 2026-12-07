---
title: "year()"
path: /documentation/foundation/date/iso8601formatstyle/year()
url: https://developer.apple.com/documentation/foundation/date/iso8601formatstyle/year()
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# year()

*Instance Method*

Modifies the ISO 8601 date format style to include the year in the formatted output.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func year() -> Date.ISO8601FormatStyle
```

## Return Value

An ISO 8601 date format style modified to include the year.

## Discussion

This example shows an ISO 8601 format with, and without, a year.

```swift
let meetingDate = Date() // Jun 23, 2021 at 12:51 PM
meetingDate.formatted(.iso8601
    .year()
    .month()
    .day()
) 
// 20210623

meetingDate.formatted(.iso8601
    .month()
    .day()
) 
// 0623
```

The default [`Date.ISO8601FormatStyle`](../iso8601formatstyle.md) includes the year.

For more information about formatting dates, see the [`Date.FormatStyle`](../formatstyle.md).

## See Also

### Modifying Dates in an ISO 8601 Format Style

- [`dateSeparator(_:)`](dateseparator(__)~afa2fd.md) — Modifies the ISO 8601 date format style to use the specified date separator.
- [`month()`](month().md) — Modifies the ISO 8601 date format style to include the month in the formatted output.
- [`weekOfYear()`](weekofyear().md) — Modifies the ISO 8601 date format style to include the week of the year in the formatted output.
- [`day()`](day().md) — Modifies the ISO 8601 date format style to include the day in the formatted output.
