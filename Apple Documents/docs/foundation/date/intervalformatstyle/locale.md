---
title: "locale"
path: /documentation/foundation/date/intervalformatstyle/locale
url: https://developer.apple.com/documentation/foundation/date/intervalformatstyle/locale
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# locale

*Instance Property*

The locale for formatting the date and time interval components.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
var locale: Locale
```

## Discussion

The default value is [`autoupdatingCurrent`](../../nslocale/autoupdatingcurrent.md). If you set this property to `nil`, the formatter resets to use `autoupdatingCurrent.`

## See Also

### Specifying Date Interval Format Styles

- [`timeZone(_:)`](timezone(__)~709003.md) — Modifies the date interval format style to use the specified time zone format.
- [`locale(_:)`](locale(__)~845ef4.md) — Modifies the date interval format style to use the specified locale.
- [`calendar`](calendar.md) — The calendar for formatting the date interval.
- [`timeZone`](timezone.md) — The time zone for formatting the date interval components.
