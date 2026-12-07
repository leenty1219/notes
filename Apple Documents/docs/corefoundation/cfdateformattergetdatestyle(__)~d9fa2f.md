---
title: "CFDateFormatterGetDateStyle(_:)"
path: /documentation/corefoundation/cfdateformattergetdatestyle(_:)
url: https://developer.apple.com/documentation/corefoundation/cfdateformattergetdatestyle(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDateFormatterGetDateStyle(_:)

*Function*

Returns the date style used to create the given date formatter object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFDateFormatterGetDateStyle(_ formatter: CFDateFormatter!) -> CFDateFormatterStyle
```

## Parameters

- `formatter`: The date formatter to examine.

## Return Value

The date style used to create `formatter`.

## See Also

### Getting Information About a Date Formatter

- [`CFDateFormatterCopyProperty(_:_:)`](cfdateformattercopyproperty(____)~a67ccb.md) — Returns a copy of a date formatter’s value for a given key.
- [`CFDateFormatterGetFormat(_:)`](cfdateformattergetformat(__)~03d232.md) — Returns a format string for the given date formatter object.
- [`CFDateFormatterGetLocale(_:)`](cfdateformattergetlocale(__)~bf5cb9.md) — Returns the locale object used to create the given date formatter object.
- [`CFDateFormatterGetTimeStyle(_:)`](cfdateformattergettimestyle(__)~9ef911.md) — Returns the time style used to create the given date formatter object.
