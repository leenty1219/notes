---
title: "CFDateFormatterGetTimeStyle(_:)"
path: /documentation/corefoundation/cfdateformattergettimestyle(_:)
url: https://developer.apple.com/documentation/corefoundation/cfdateformattergettimestyle(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDateFormatterGetTimeStyle(_:)

*Function*

Returns the time style used to create the given date formatter object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFDateFormatterGetTimeStyle(_ formatter: CFDateFormatter!) -> CFDateFormatterStyle
```

## Parameters

- `formatter`: The date formatter to examine.

## Return Value

The time style used to create `formatter`.

## See Also

### Getting Information About a Date Formatter

- [`CFDateFormatterCopyProperty(_:_:)`](cfdateformattercopyproperty(____)~a67ccb.md) — Returns a copy of a date formatter’s value for a given key.
- [`CFDateFormatterGetDateStyle(_:)`](cfdateformattergetdatestyle(__)~d9fa2f.md) — Returns the date style used to create the given date formatter object.
- [`CFDateFormatterGetFormat(_:)`](cfdateformattergetformat(__)~03d232.md) — Returns a format string for the given date formatter object.
- [`CFDateFormatterGetLocale(_:)`](cfdateformattergetlocale(__)~bf5cb9.md) — Returns the locale object used to create the given date formatter object.
