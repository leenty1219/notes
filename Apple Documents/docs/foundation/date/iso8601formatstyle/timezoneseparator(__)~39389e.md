---
title: "timeZoneSeparator(_:)"
path: /documentation/foundation/date/iso8601formatstyle/timezoneseparator(_:)
url: https://developer.apple.com/documentation/foundation/date/iso8601formatstyle/timezoneseparator(_:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# timeZoneSeparator(_:)

*Instance Method*

Modifies the ISO 8601 date format style to use the specified time zone separator.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func timeZoneSeparator(_ separator: Date.ISO8601FormatStyle.TimeZoneSeparator) -> Date.ISO8601FormatStyle
```

## Parameters

- `separator`: Character used to separate the time and time zone in a date.

## Return Value

An ISO 8601 date format style modified to include the specified time zone separator style.

## Discussion

Possible values of [`Date.ISO8601FormatStyle.TimeZoneSeparator`](timezoneseparator-swift.enum.md) are [`Date.ISO8601FormatStyle.TimeZoneSeparator.colon`](timezoneseparator-swift.enum/colon.md) and [`Date.ISO8601FormatStyle.TimeZoneSeparator.omitted`](timezoneseparator-swift.enum/omitted.md).

For more information about ISO 8601 formatted dates, see the [`Date.ISO8601FormatStyle`](../iso8601formatstyle.md).

## See Also

### Modifying Times in an ISO 8601 Format Style

- [`time(includingFractionalSeconds:)`](time(includingfractionalseconds_)~615919.md) — Modifies the ISO 8601 date format style to include the time in the formatted output.
- [`timeSeparator(_:)`](timeseparator(__)~49f99c.md) — Modifies the ISO 8601 date format style to use the specified time separator.
- [`timeZone(separator:)`](timezone(separator_)~ec1a44.md) — Modifies the ISO 8601 date format style to include the time zone in the formatted output.
