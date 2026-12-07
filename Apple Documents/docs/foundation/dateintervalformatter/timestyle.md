---
title: "timeStyle"
path: /documentation/foundation/dateintervalformatter/timestyle
url: https://developer.apple.com/documentation/foundation/dateintervalformatter/timestyle
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# timeStyle

*Instance Property*

The style to use when formatting hour, minute, and second information.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var timeStyle: DateIntervalFormatter.Style { get set }
```

## Discussion

Set this property to an appropriate value before generating string values. The default value of this property is [`DateIntervalFormatter.Style.none`](style/none.md).

## See Also

### Configuring the Formatter Options

- [`dateStyle`](datestyle.md) — The style to use when formatting day, month, and year information.
- [`dateTemplate`](datetemplate.md) — The template for formatting one date and time value.
- [`calendar`](calendar.md) — The calendar to use for date values.
- [`locale`](locale.md) — The locale to use when formatting date and time values.
- [`timeZone`](timezone.md) — The time zone with which to specify time values.
