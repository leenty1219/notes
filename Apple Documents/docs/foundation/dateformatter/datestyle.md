---
title: "dateStyle"
path: /documentation/foundation/dateformatter/datestyle
url: https://developer.apple.com/documentation/foundation/dateformatter/datestyle
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# dateStyle

*Instance Property*

The date style of the receiver.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var dateStyle: DateFormatter.Style { get set }
```

## See Also

### Managing Formats and Styles

- [`timeStyle`](timestyle.md) — The time style of the receiver.
- [`dateFormat`](dateformat.md) — The date format string used by the receiver.
- [`setLocalizedDateFormatFromTemplate(_:)`](setlocalizeddateformatfromtemplate(__)~47585b.md) — Sets the date format from a template using the specified locale for the receiver.
- [`dateFormat(fromTemplate:options:locale:)`](dateformat(fromtemplate_options_locale_)~d0ec5c.md) — Returns a localized date format string representing the given date format components arranged appropriately for the specified locale.
- [`formattingContext`](formattingcontext.md) — The capitalization formatting context used when formatting a date.
