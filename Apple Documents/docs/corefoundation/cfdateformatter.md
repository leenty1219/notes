---
title: "CFDateFormatter"
path: /documentation/corefoundation/cfdateformatter
url: https://developer.apple.com/documentation/corefoundation/cfdateformatter
kind: class
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDateFormatter

*Class*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CFDateFormatter
```

## Overview

CFDateFormatter objects format the textual representations of CFDate and CFAbsoluteTime objects, and convert textual representations of dates and times into CFDate and CFAbsoluteTime objects. You can express the representation of dates and times very flexibly, for example “Thu 22 Dec 1994” is just as acceptable as “12/22/94.” You specify how strings are formatted and parsed by setting a format string and other properties of a CFDateFomatter object.

The format of the format string itself is defined by Unicode Technical Standard #35; the version of the standard used varies with release of the operating system, and is described in [Introduction to Data Formatting Programming Guide For Cocoa](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/DataFormatting/DataFormatting.html#//apple_ref/doc/uid/10000029).

> **Note**
>
>  CFDateFormatter is not thread safe, so you must not mutate a given date formatter simultaneously from multiple threads.

## Topics

### Creating a Date Formatter

- [`CFDateFormatterCreate(_:_:_:_:)`](cfdateformattercreate(________)~e7e627.md) — Creates a new CFDateFormatter object, localized to the given locale, which will format dates to the given date and time styles.

### Configuring a Date Formatter

- [`CFDateFormatterSetFormat(_:_:)`](cfdateformattersetformat(____)~8df22f.md) — Sets the format string of the given date formatter to the specified value.
- [`CFDateFormatterSetProperty(_:_:_:)`](cfdateformattersetproperty(______)~f05882.md) — Sets a date formatter property using a key-value pair.

### Parsing Strings

- [`CFDateFormatterCreateDateFromString(_:_:_:_:)`](cfdateformattercreatedatefromstring(________)~745952.md) — Returns a date object representing a given string.
- [`CFDateFormatterGetAbsoluteTimeFromString(_:_:_:_:)`](cfdateformattergetabsolutetimefromstring(________)~0133fa.md) — Returns an absolute time object representing a given string.

### Creating Strings From Data

- [`CFDateFormatterCreateStringWithAbsoluteTime(_:_:_:)`](cfdateformattercreatestringwithabsolutetime(______)~529287.md) — Returns a string representation of the given absolute time using the specified date formatter.
- [`CFDateFormatterCreateStringWithDate(_:_:_:)`](cfdateformattercreatestringwithdate(______)~028a7f.md) — Returns a string representation of the given date using the specified date formatter.
- [`CFDateFormatterCreateDateFormatFromTemplate(_:_:_:_:)`](cfdateformattercreatedateformatfromtemplate(________)~dac93c.md) — Returns a localized date format string representing the given date format components arranged appropriately for the specified locale.

### Getting Information About a Date Formatter

- [`CFDateFormatterCopyProperty(_:_:)`](cfdateformattercopyproperty(____)~a67ccb.md) — Returns a copy of a date formatter’s value for a given key.
- [`CFDateFormatterGetDateStyle(_:)`](cfdateformattergetdatestyle(__)~d9fa2f.md) — Returns the date style used to create the given date formatter object.
- [`CFDateFormatterGetFormat(_:)`](cfdateformattergetformat(__)~03d232.md) — Returns a format string for the given date formatter object.
- [`CFDateFormatterGetLocale(_:)`](cfdateformattergetlocale(__)~bf5cb9.md) — Returns the locale object used to create the given date formatter object.
- [`CFDateFormatterGetTimeStyle(_:)`](cfdateformattergettimestyle(__)~9ef911.md) — Returns the time style used to create the given date formatter object.

### Getting the CFDateFormatter Type ID

- [`CFDateFormatterGetTypeID()`](cfdateformattergettypeid().md) — Returns the type identifier for CFDateFormatter.

### Data Types

- [`CFDateFormatterStyle`](cfdateformatterstyle.md) — Data type for predefined date and time format styles.

### Constants

- [Date Formatter Styles](date_formatter_styles.md) — Predefined date and time format styles.
- [Date Formatter Property Keys](date-formatter-property-keys.md) — Keys used in key-value pairs to discover and specify the value of date formatter properties—used in conjunction with [`CFDateFormatterCopyProperty(_:_:)`](cfdateformattercopyproperty(____)~a67ccb.md) and [`CFDateFormatterSetProperty(_:_:...
- [Calendar Names](calendar-names.md) — Calendar names used by CFDateFormatter.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Related Documentation

- [Data Formatting Guide for Core Foundation](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFDataFormatting/Articles/CFDataFormatting.html#//apple_ref/doc/uid/10000176i)

### Opaque Types

- [`CFAllocator`](cfallocator.md)
- [`CFArray`](cfarray.md)
- [`CFAttributedString`](cfattributedstring.md)
- [`CFBag`](cfbag.md)
- [`CFBinaryHeap`](cfbinaryheap.md)
- [`CFBitVector`](cfbitvector.md)
- [`CFBoolean`](cfboolean.md)
- [`CFBundle`](cfbundle.md)
- [`CFCalendar`](cfcalendar.md)
- [`CFCharacterSet`](cfcharacterset.md)
- [`CFData`](cfdata.md)
- [`CFDate`](cfdate.md)
- [`CFDictionary`](cfdictionary.md)
- [`CFError`](cferror.md)
- [`CFFileDescriptor`](cffiledescriptor.md)
