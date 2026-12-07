---
title: "calendar"
path: /documentation/foundation/relativedatetimeformatter/calendar
url: https://developer.apple.com/documentation/foundation/relativedatetimeformatter/calendar
kind: property
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# calendar

*Instance Property*

The calendar to use for formatting values that don’t have an inherent calendar of their own.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var calendar: Calendar! { get set }
```

## Discussion

Defaults to [`autoupdatingCurrent`](../nscalendar/autoupdatingcurrent.md). If you set this property to `nil`, the formatter resets to using [`autoupdatingCurrent`](../nscalendar/autoupdatingcurrent.md).

## See Also

### Configuring Formatter Options

- [`locale`](locale.md) — The locale to use when formatting the date.
- [`dateTimeStyle`](datetimestyle-swift.property.md) — The style to use when describing a relative date, for example “yesterday” or “1 day ago”.
- [`RelativeDateTimeFormatter.DateTimeStyle`](datetimestyle-swift.enum.md) — A type that represents the style to use when formatting relative dates, such as “1 week ago” or “last week”.
- [`unitsStyle`](unitsstyle-swift.property.md) — The style to use when formatting the quantity or the name of the unit, such as “1 day ago” or “one day ago”.
- [`RelativeDateTimeFormatter.UnitsStyle`](unitsstyle-swift.enum.md) — A type that represents the style to use when formatting the units of relative dates.
- [`formattingContext`](formattingcontext.md) — A description of where the formatted string will appear, allowing the formatter to capitalize the output appropriately.
