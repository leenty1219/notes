---
title: "timeZone(separator:)"
path: /documentation/foundation/date/iso8601formatstyle/timezone(separator:)
url: https://developer.apple.com/documentation/foundation/date/iso8601formatstyle/timezone(separator:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# timeZone(separator:)

*Instance Method*

Modifies the ISO 8601 date format style to include the time zone in the formatted output.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func timeZone(separator: Date.ISO8601FormatStyle.TimeZoneSeparator) -> Date.ISO8601FormatStyle
```

## Parameters

- `separator`: Character used to separate the time and time zone in a date.

## Return Value

An ISO 8601 date format style modified to include the time zone.

## Discussion

The default [`Date.ISO8601FormatStyle`](../iso8601formatstyle.md) doesn’t include the time zone.

For more information about formatting dates, see the [`Date.FormatStyle`](../formatstyle.md).

## See Also

### Modifying Times in an ISO 8601 Format Style

- [`time(includingFractionalSeconds:)`](time(includingfractionalseconds_)~615919.md) — Modifies the ISO 8601 date format style to include the time in the formatted output.
- [`timeSeparator(_:)`](timeseparator(__)~49f99c.md) — Modifies the ISO 8601 date format style to use the specified time separator.
- [`timeZoneSeparator(_:)`](timezoneseparator(__)~39389e.md) — Modifies the ISO 8601 date format style to use the specified time zone separator.
