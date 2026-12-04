---
title: "CFDateFormatterSetFormat(_:_:)"
path: /documentation/corefoundation/cfdateformattersetformat(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfdateformattersetformat(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDateFormatterSetFormat(_:_:)

*Function*

Sets the format string of the given date formatter to the specified value.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFDateFormatterSetFormat(_ formatter: CFDateFormatter!, _ formatString: CFString!)
```

## Parameters

- `formatter`: The date formatter to modify.
- `formatString`: The format string for `formatter`. The syntax of this string is defined by [Unicode Technical Standard #35](http://www.unicode.org/reports/tr35/tr35-31/tr35-dates.html#Date_Format_Patterns)..

## Discussion

The format string may override other properties previously set using other functions. If this function is not called, the default value of the format string is derived from the date formatter’s date and time styles.

## See Also

### Configuring a Date Formatter

- [`CFDateFormatterSetProperty(_:_:_:)`](cfdateformattersetproperty(______)~f05882.md) — Sets a date formatter property using a key-value pair.
