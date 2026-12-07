---
title: "CFDateFormatterCreateStringWithAbsoluteTime(_:_:_:)"
path: /documentation/corefoundation/cfdateformattercreatestringwithabsolutetime(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfdateformattercreatestringwithabsolutetime(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDateFormatterCreateStringWithAbsoluteTime(_:_:_:)

*Function*

Returns a string representation of the given absolute time using the specified date formatter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFDateFormatterCreateStringWithAbsoluteTime(_ allocator: CFAllocator!, _ formatter: CFDateFormatter!, _ at: CFAbsoluteTime) -> CFString!
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new object. Pass `NULL` or kCFAllocatorDefault to use the current default allocator.
- `formatter`: The date formatter object that specifies the format of the returned string.
- `at`: The absolute time for which to generate a string representation.

## Return Value

A new string that represents `at` in the specified format. Returns `NULL` if there was a problem creating the object. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Creating Strings From Data

- [`CFDateFormatterCreateStringWithDate(_:_:_:)`](cfdateformattercreatestringwithdate(______)~028a7f.md) — Returns a string representation of the given date using the specified date formatter.
- [`CFDateFormatterCreateDateFormatFromTemplate(_:_:_:_:)`](cfdateformattercreatedateformatfromtemplate(________)~dac93c.md) — Returns a localized date format string representing the given date format components arranged appropriately for the specified locale.
