---
title: "CFDateFormatterCreateStringWithDate(_:_:_:)"
path: /documentation/corefoundation/cfdateformattercreatestringwithdate(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfdateformattercreatestringwithdate(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDateFormatterCreateStringWithDate(_:_:_:)

*Function*

Returns a string representation of the given date using the specified date formatter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFDateFormatterCreateStringWithDate(_ allocator: CFAllocator!, _ formatter: CFDateFormatter!, _ date: CFDate!) -> CFString!
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new object. Pass `NULL` or kCFAllocatorDefault to use the current default allocator.
- `formatter`: The date formatter object that specifies the format of the returned string.
- `date`: The date object for which to create a string representation.

## Return Value

A new string that represents `date` in the specified format. Returns `NULL` if there was a problem creating the object. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Creating Strings From Data

- [`CFDateFormatterCreateStringWithAbsoluteTime(_:_:_:)`](cfdateformattercreatestringwithabsolutetime(______)~529287.md) — Returns a string representation of the given absolute time using the specified date formatter.
- [`CFDateFormatterCreateDateFormatFromTemplate(_:_:_:_:)`](cfdateformattercreatedateformatfromtemplate(________)~dac93c.md) — Returns a localized date format string representing the given date format components arranged appropriately for the specified locale.
