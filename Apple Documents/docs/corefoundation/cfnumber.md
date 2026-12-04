---
title: "CFNumber"
path: /documentation/corefoundation/cfnumber
url: https://developer.apple.com/documentation/corefoundation/cfnumber
kind: class
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFNumber

*Class*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CFNumber
```

## Overview

CFNumber encapsulates C scalar (numeric) types. It provides functions for setting and accessing the value as any basic C type. It also provides a compare function to determine the ordering of two CFNumber objects. CFNumber objects are used to wrap numerical values for use in Core Foundation property lists and collections.

CFNumber objects are not intended as a replacement for C scalar values and should not be used in APIs or implementations where scalar values are more appropriate and efficient.

> **Note**
>
>  In order to improve performance, some commonly-used numbers (such as `0` and `1`) are uniqued. You should not expect that allocating multiple CFNumber instances will necessarily result in distinct objects.

CFNumber is “toll-free bridged” with its Cocoa Foundation counterpart, [`NSNumber`](../foundation/nsnumber.md). This means that the Core Foundation type is interchangeable in function or method calls with the bridged Foundation object. Therefore, in a method where you see an `NSNumber *` parameter, you can pass in a `CFNumberRef`, and in a function where you see a `CFNumberRef` parameter, you can pass in an NSNumber instance. This fact also applies to concrete subclasses of NSNumber. See [Toll-Free Bridged Types](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFDesignConcepts/Articles/tollFreeBridgedTypes.html#//apple_ref/doc/uid/TP40010677) for more information on toll-free bridging.

## Topics

### Creating a Number

- [`CFNumberCreate(_:_:_:)`](cfnumbercreate(______)~005584.md) — Creates a CFNumber object using a specified value.

### Getting Information About Numbers

- [`CFNumberGetByteSize(_:)`](cfnumbergetbytesize(__)~d288bf.md) — Returns the number of bytes used by a CFNumber object to store its value.
- [`CFNumberGetType(_:)`](cfnumbergettype(__)~48fad6.md) — Returns the type used by a CFNumber object to store its value.
- [`CFNumberGetValue(_:_:_:)`](cfnumbergetvalue(______)~697051.md) — Obtains the value of a CFNumber object cast to a specified type.
- [`CFNumberIsFloatType(_:)`](cfnumberisfloattype(__)~d4408c.md) — Determines whether a CFNumber object contains a value stored as one of the defined floating point types.

### Comparing Numbers

- [`CFNumberCompare(_:_:_:)`](cfnumbercompare(______)~b7a463.md) — Compares two CFNumber objects and returns a comparison result.

### Getting the CFNumber Type ID

- [`CFNumberGetTypeID()`](cfnumbergettypeid().md) — Returns the type identifier for the CFNumber opaque type.

### Constants

- [`CFNumberType`](cfnumbertype.md) — Flags used by CFNumber to indicate the data type of a value.
- [Predefined Values](predefined-values.md) — CFNumber provides some predefined number values.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Related Documentation

- [Property List Programming Topics for Core Foundation](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFPropertyLists/CFPropertyLists.html#//apple_ref/doc/uid/10000130i)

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
- [`CFDateFormatter`](cfdateformatter.md)
- [`CFDictionary`](cfdictionary.md)
- [`CFError`](cferror.md)
