---
title: "locale"
path: /documentation/foundation/date/relativeformatstyle/locale
url: https://developer.apple.com/documentation/foundation/date/relativeformatstyle/locale
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# locale

*Instance Property*

The locale to use when formatting the relative date.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
var locale: Locale
```

## Discussion

The default value is [`autoupdatingCurrent`](../../nslocale/autoupdatingcurrent.md). If you set this property to `nil`, the format style resets to using [`autoupdatingCurrent`](../../nslocale/autoupdatingcurrent.md).

## See Also

### Modifying a Relative Date Format Style

- [`presentation`](presentation-swift.property.md) — Specifies the style to use when describing a relative date, such as “1 day ago” or “yesterday”.
- [`unitsStyle`](unitsstyle-swift.property.md) — The style to use when formatting the quantity or the name of the unit, such as “1 day ago” or “one day ago”.
- [`calendar`](calendar.md) — The calendar to use when formatting relative dates.
- [`capitalizationContext`](capitalizationcontext.md) — The capitalization context to use when formatting the relative dates.
- [`locale(_:)`](locale(__)~845ef4.md) — Modifies the relative date format style to use the specified locale.
