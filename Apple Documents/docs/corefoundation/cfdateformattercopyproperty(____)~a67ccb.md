---
title: "CFDateFormatterCopyProperty(_:_:)"
path: /documentation/corefoundation/cfdateformattercopyproperty(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfdateformattercopyproperty(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDateFormatterCopyProperty(_:_:)

*Function*

Returns a copy of a date formatter’s value for a given key.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFDateFormatterCopyProperty(_ formatter: CFDateFormatter!, _ key: CFDateFormatterKey!) -> CFTypeRef!
```

## Parameters

- `formatter`: The date formatter to examine.
- `key`: The property key for the value to obtain. See [Date Formatter Property Keys](date-formatter-property-keys.md) for a description of possible values for this parameter.

## Return Value

A CFType object that is a copy of the property value for `key`, or `NULL` if there is no value specified for `key`. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Getting Information About a Date Formatter

- [`CFDateFormatterGetDateStyle(_:)`](cfdateformattergetdatestyle(__)~d9fa2f.md) — Returns the date style used to create the given date formatter object.
- [`CFDateFormatterGetFormat(_:)`](cfdateformattergetformat(__)~03d232.md) — Returns a format string for the given date formatter object.
- [`CFDateFormatterGetLocale(_:)`](cfdateformattergetlocale(__)~bf5cb9.md) — Returns the locale object used to create the given date formatter object.
- [`CFDateFormatterGetTimeStyle(_:)`](cfdateformattergettimestyle(__)~9ef911.md) — Returns the time style used to create the given date formatter object.
