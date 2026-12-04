---
title: "amSymbol"
path: /documentation/foundation/calendar/amsymbol
url: https://developer.apple.com/documentation/foundation/calendar/amsymbol
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# amSymbol

*Instance Property*

The symbol used to represent “AM”, localized to the Calendar’s `locale`.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var amSymbol: String { get }
```

## Discussion

For example, for English in the Gregorian calendar, returns `"AM"`.

> **Note**
>
>  By default, Calendars have no locale set. If you wish to receive a localized answer, be sure to set the `locale` property first - most likely to `Locale.autoupdatingCurrent`.

## See Also

### Getting AM and PM symbols

- [`pmSymbol`](pmsymbol.md) — The symbol used to represent “PM”, localized to the Calendar’s `locale`.
