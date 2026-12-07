---
title: "CFDate"
path: /documentation/corefoundation/cfdate
url: https://developer.apple.com/documentation/corefoundation/cfdate
kind: class
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDate

*Class*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CFDate
```

## Overview

`CFDate` objects store dates and times that can be compared to other dates and times. `CFDate` objects are immutable—there is no mutable counterpart for this opaque type.

`CFDate` provides functions for creating dates, comparing dates, and computing intervals. You use the [`CFDateCreate(_:_:)`](cfdatecreate(____)~36510b.md) function to create `CFDate` objects. You use the [`CFDateCompare(_:_:_:)`](cfdatecompare(______)~87f5e9.md) function to compare two dates, and the [`CFDateGetTimeIntervalSinceDate(_:_:)`](cfdategettimeintervalsincedate(____)~9ee458.md) function to compute a time interval. Additional functions for managing dates and times are described in [Time Utilities](time-utilities.md)

`CFDate` is “toll-free bridged” with its Cocoa Foundation counterpart, [`NSDate`](../foundation/nsdate.md). What this means is that the Core Foundation type is interchangeable in function or method calls with the bridged Foundation object. In other words, in a method where you see an `NSDate *` parameter, you can pass in a `CFDateRef`, and in a function where you see a `CFDateRef` parameter, you can pass in an `NSDate` instance. This also applies to concrete subclasses of `NSDate`. See Interchangeable Data Types for more information on toll-free bridging.

## Topics

### CFDate Miscellaneous Functions

- [`CFDateCompare(_:_:_:)`](cfdatecompare(______)~87f5e9.md) — Compares two `CFDate` objects and returns a comparison result.
- [`CFDateCreate(_:_:)`](cfdatecreate(____)~36510b.md) — Creates a `CFDate` object given an absolute time.
- [`CFDateGetAbsoluteTime(_:)`](cfdategetabsolutetime(__)~d54797.md) — Returns a `CFDate` object’s absolute time.
- [`CFDateGetTimeIntervalSinceDate(_:_:)`](cfdategettimeintervalsincedate(____)~9ee458.md) — Returns the number of elapsed seconds between the given `CFDate` objects.
- [`CFDateGetTypeID()`](cfdategettypeid().md) — Returns the type identifier for the `CFDate` opaque type.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Related Documentation

- [Property List Programming Topics for Core Foundation](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFPropertyLists/CFPropertyLists.html#//apple_ref/doc/uid/10000130i)
- [Date and Time Programming Guide for Core Foundation](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFDatesAndTimes/CFDatesAndTimes.html#//apple_ref/doc/uid/10000125i)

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
- [`CFDateFormatter`](cfdateformatter.md)
- [`CFDictionary`](cfdictionary.md)
- [`CFError`](cferror.md)
- [`CFFileDescriptor`](cffiledescriptor.md)
