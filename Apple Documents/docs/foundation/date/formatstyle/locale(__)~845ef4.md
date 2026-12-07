---
title: "locale(_:)"
path: /documentation/foundation/date/formatstyle/locale(_:)
url: https://developer.apple.com/documentation/foundation/date/formatstyle/locale(_:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# locale(_:)

*Instance Method*

Modifies the date format style to use the specified locale.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func locale(_ locale: Locale) -> Date.FormatStyle
```

## Parameters

- `locale`: The locale to use when formatting a date.

## Return Value

A date format style with the provided locale.

## See Also

### Modifying a Date Format Style

- [`timeZone`](timezone.md) — The time zone to use when formatting the date and time components.
- [`calendar`](calendar.md) — The calendar to use when formatting the date.
- [`capitalizationContext`](capitalizationcontext.md) — The capitalization context to use when formatting the date.
- [`locale`](locale.md) — The locale to use when formatting the date and time components.
