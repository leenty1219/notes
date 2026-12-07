---
title: "dateFormat"
path: /documentation/foundation/dateformatter/dateformat
url: https://developer.apple.com/documentation/foundation/dateformatter/dateformat
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# dateFormat

*Instance Property*

The date format string used by the receiver.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var dateFormat: String! { get set }
```

## Discussion

See [Data Formatting Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/DataFormatting/DataFormatting.html#//apple_ref/doc/uid/10000029i) for a list of the conversion specifiers permitted in date format strings.

You should only set this property when working with fixed format representations, as discussed in [Working With Fixed Format Date Representations](../dateformatter.md#Working-With-Fixed-Format-Date-Representations). For user-visible representations, you should use the [`dateStyle`](datestyle.md) and [`timeStyle`](timestyle.md) properties, or the [`setLocalizedDateFormatFromTemplate(_:)`](setlocalizeddateformatfromtemplate(__)~47585b.md) method if your desired format cannot be achieved using the predefined styles; both of these properties and this method provide a localized date representation appropriate for display to the user.

## See Also

### Managing Formats and Styles

- [`dateStyle`](datestyle.md) — The date style of the receiver.
- [`timeStyle`](timestyle.md) — The time style of the receiver.
- [`setLocalizedDateFormatFromTemplate(_:)`](setlocalizeddateformatfromtemplate(__)~47585b.md) — Sets the date format from a template using the specified locale for the receiver.
- [`dateFormat(fromTemplate:options:locale:)`](dateformat(fromtemplate_options_locale_)~d0ec5c.md) — Returns a localized date format string representing the given date format components arranged appropriately for the specified locale.
- [`formattingContext`](formattingcontext.md) — The capitalization formatting context used when formatting a date.
