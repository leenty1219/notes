---
title: "dateStyle"
path: /documentation/foundation/dateintervalformatter/datestyle
url: https://developer.apple.com/documentation/foundation/dateintervalformatter/datestyle
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# dateStyle

*Instance Property*

The style to use when formatting day, month, and year information.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var dateStyle: DateIntervalFormatter.Style { get set }
```

## Discussion

Set this property to an appropriate value before generating string values. The default value of this property is [`DateIntervalFormatter.Style.none`](style/none.md).

## See Also

### Configuring the Formatter Options

- [`timeStyle`](timestyle.md) — The style to use when formatting hour, minute, and second information.
- [`dateTemplate`](datetemplate.md) — The template for formatting one date and time value.
- [`calendar`](calendar.md) — The calendar to use for date values.
- [`locale`](locale.md) — The locale to use when formatting date and time values.
- [`timeZone`](timezone.md) — The time zone with which to specify time values.
