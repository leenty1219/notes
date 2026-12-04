---
title: "locale"
path: /documentation/foundation/date/formatstyle/locale
url: https://developer.apple.com/documentation/foundation/date/formatstyle/locale
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# locale

*Instance Property*

The locale to use when formatting the date and time components.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
var locale: Locale
```

## Discussion

The default value is [`autoupdatingCurrent`](../../nslocale/autoupdatingcurrent.md). If you set this property to `nil`, the formatter resets to using `autoupdatingCurrent.`

## See Also

### Modifying a Date Format Style

- [`locale(_:)`](locale(__)~845ef4.md) — Modifies the date format style to use the specified locale.
- [`timeZone`](timezone.md) — The time zone to use when formatting the date and time components.
- [`calendar`](calendar.md) — The calendar to use when formatting the date.
- [`capitalizationContext`](capitalizationcontext.md) — The capitalization context to use when formatting the date.
