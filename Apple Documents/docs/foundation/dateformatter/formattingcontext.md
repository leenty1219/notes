---
title: "formattingContext"
path: /documentation/foundation/dateformatter/formattingcontext
url: https://developer.apple.com/documentation/foundation/dateformatter/formattingcontext
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# formattingContext

*Instance Property*

The capitalization formatting context used when formatting a date.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var formattingContext: Formatter.Context { get set }
```

## Discussion

The formatting context allows the formatter to apply appropriate capitalization depending on how the how the string will be used, and whether the locale makes capitalization distinctions.

## See Also

### Managing Formats and Styles

- [`dateStyle`](datestyle.md) — The date style of the receiver.
- [`timeStyle`](timestyle.md) — The time style of the receiver.
- [`dateFormat`](dateformat.md) — The date format string used by the receiver.
- [`setLocalizedDateFormatFromTemplate(_:)`](setlocalizeddateformatfromtemplate(__)~47585b.md) — Sets the date format from a template using the specified locale for the receiver.
- [`dateFormat(fromTemplate:options:locale:)`](dateformat(fromtemplate_options_locale_)~d0ec5c.md) — Returns a localized date format string representing the given date format components arranged appropriately for the specified locale.
