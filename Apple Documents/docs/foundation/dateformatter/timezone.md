---
title: "timeZone"
path: /documentation/foundation/dateformatter/timezone
url: https://developer.apple.com/documentation/foundation/dateformatter/timezone
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# timeZone

*Instance Property*

The time zone for the receiver.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var timeZone: TimeZone! { get set }
```

## Discussion

If unspecified, the system time zone is used.

## See Also

### Managing Attributes

- [`calendar`](calendar.md) — The calendar for the receiver.
- [`defaultDate`](defaultdate.md) — The default date for the receiver.
- [`locale`](locale.md) — The locale for the receiver.
- [`twoDigitStartDate`](twodigitstartdate.md) — The earliest date that can be denoted by a two-digit year specifier.
- [`gregorianStartDate`](gregorianstartdate.md) — The start date of the Gregorian calendar for the receiver.
