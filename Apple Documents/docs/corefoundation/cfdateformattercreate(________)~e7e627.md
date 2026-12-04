---
title: "CFDateFormatterCreate(_:_:_:_:)"
path: /documentation/corefoundation/cfdateformattercreate(_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfdateformattercreate(_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDateFormatterCreate(_:_:_:_:)

*Function*

Creates a new CFDateFormatter object, localized to the given locale, which will format dates to the given date and time styles.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFDateFormatterCreate(_ allocator: CFAllocator!, _ locale: CFLocale!, _ dateStyle: CFDateFormatterStyle, _ timeStyle: CFDateFormatterStyle) -> CFDateFormatter!
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new object. Pass `NULL` or kCFAllocatorDefault to use the current default allocator.
- `locale`: The locale to use for localization. If `NULL` uses the default system local. Use [`CFLocaleCopyCurrent()`](cflocalecopycurrent().md) to specify the locale of the current user.
- `dateStyle`: The date style to use when formatting dates. See [Date Formatter Styles](date_formatter_styles.md) for possible values.
- `timeStyle`: The time style to use when formatting times. See [Date Formatter Styles](date_formatter_styles.md) for possible values.

## Return Value

A new date formatter, localized to the given locale, which will format dates to the given date and time styles. Returns `NULL` if there was a problem creating the object. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

You can use `kCFDateFormatterNoStyle` to suppress output for the date or time. The following code fragment illustrates the creation and use of a date formatter that only outputs the date information (memory management is omitted for clarity).

```objc
CFLocaleRef locale = CFLocaleCreate(kCFAllocatorDefault, CFSTR("en_GB"));
 
CFDateFormatterRef formatter = CFDateFormatterCreate(
        kCFAllocatorDefault, locale, kCFDateFormatterMediumStyle, kCFDateFormatterNoStyle);
 
CFDateRef date = CFDateCreate(kCFAllocatorDefault, 123456);
CFStringRef dateAsString = CFDateFormatterCreateStringWithDate (
        kCFAllocatorDefault, formatter, date);
 
CFShow(dateAsString);
// outputs "2 Jan 2001"
```
