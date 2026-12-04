---
title: "CFTimeZoneCreateWithTimeIntervalFromGMT(_:_:)"
path: /documentation/corefoundation/cftimezonecreatewithtimeintervalfromgmt(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cftimezonecreatewithtimeintervalfromgmt(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFTimeZoneCreateWithTimeIntervalFromGMT(_:_:)

*Function*

Returns a time zone object for the specified time interval offset from Greenwich Mean Time (GMT).

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFTimeZoneCreateWithTimeIntervalFromGMT(_ allocator: CFAllocator!, _ ti: CFTimeInterval) -> CFTimeZone!
```

## Parameters

- `allocator`: The allocator object to use to allocate memory for the new time zone. Pass `NULL` or kCFAllocatorDefault to use the current default allocator.
- `ti`: The offset, from GMT, of the new time zone.

## Return Value

A new time zone whose offset from GMT is given by the interval `ti`. The name of the new time zone is GMT +/- the offset, in hours and minutes. Time zones created with this function never have daylight savings, and the offset is constant no matter what the date. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Creating a Time Zone

- [`CFTimeZoneCreateWithName(_:_:_:)`](cftimezonecreatewithname(______)~f1c862.md) — Returns the time zone object identified by a given name or abbreviation.
- [`CFTimeZoneCreate(_:_:_:)`](cftimezonecreate(______)~15c721.md) — Creates a time zone with a given name and data.
