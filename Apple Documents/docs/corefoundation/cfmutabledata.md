---
title: "CFMutableData"
path: /documentation/corefoundation/cfmutabledata
url: https://developer.apple.com/documentation/corefoundation/cfmutabledata
kind: class
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFMutableData

*Class*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CFMutableData
```

## Overview

CFMutableData manages dynamic binary data. The basic interface for managing binary data is provided by [`CFData`](cfdata.md). CFMutableData adds functions to modify the contents of a binary data object.

You create a mutable data object using either the [`CFDataCreateMutable(_:_:)`](cfdatacreatemutable(____)~ac688c.md) or [`CFDataCreateMutableCopy(_:_:_:)`](cfdatacreatemutablecopy(______)~9350c7.md) function.

Bytes are added to a data object with the [`CFDataAppendBytes(_:_:_:)`](cfdataappendbytes(______)~dba852.md) function. Bytes are removed from a data object with the [`CFDataDeleteBytes(_:_:)`](cfdatadeletebytes(____)~2dc10a.md) function.

> **Important**
>
>  Many of the CFMutableData functions take a [`CFIndex`](cfindex.md) `length` or `capacity` argument. You must not pass a negative number for such values—this may introduce a security risk.

CFMutableData is “toll-free bridged” with its Cocoa Foundation counterpart, [`NSMutableData`](../foundation/nsmutabledata.md). What this means is that the Core Foundation type is interchangeable in function or method calls with the bridged Foundation object. In other words, in a method where you see an `NSMutableData *` parameter, you can pass in a `CFMutableDataRef`, and in a function where you see a `CFMutableDataRef` parameter, you can pass in an `NSMutableData` instance. This also applies to concrete subclasses of `NSMutableData`. See [Toll-Free Bridged Types](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFDesignConcepts/Articles/tollFreeBridgedTypes.html#//apple_ref/doc/uid/TP40010677) for more information on toll-free bridging.

## Topics

### Creating a Mutable Data Object

- [`CFDataCreateMutable(_:_:)`](cfdatacreatemutable(____)~ac688c.md) — Creates an empty CFMutableData object.
- [`CFDataCreateMutableCopy(_:_:_:)`](cfdatacreatemutablecopy(______)~9350c7.md) — Creates a CFMutableData object by copying another CFData object.

### Accessing Data

- [`CFDataGetMutableBytePtr(_:)`](cfdatagetmutablebyteptr(__)~2f6ca7.md) — Returns a pointer to a mutable byte buffer of a CFMutableData object.

### Modifying a Mutable Data Object

- [`CFDataAppendBytes(_:_:_:)`](cfdataappendbytes(______)~dba852.md) — Appends the bytes from a byte buffer to the contents of a CFData object.
- [`CFDataDeleteBytes(_:_:)`](cfdatadeletebytes(____)~2dc10a.md) — Deletes the bytes in a CFMutableData object within a specified range.
- [`CFDataReplaceBytes(_:_:_:_:)`](cfdatareplacebytes(________)~8359c4.md) — Replaces those bytes in a CFMutableData object that fall within a specified range with other bytes.
- [`CFDataIncreaseLength(_:_:)`](cfdataincreaselength(____)~063a75.md) — Increases the length of a CFMutableData object’s internal byte buffer, zero-filling the extension to the buffer.
- [`CFDataSetLength(_:_:)`](cfdatasetlength(____)~598a70.md) — Resets the length of a CFMutableData object’s internal byte buffer.

## Relationships

### Inherits From

- [`CFData`](cfdata.md)

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Related Documentation

- [Property List Programming Topics for Core Foundation](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFPropertyLists/CFPropertyLists.html#//apple_ref/doc/uid/10000130i)
- [Binary Data Programming Guide for Core Foundation](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFBinaryData/CFBinaryData.html#//apple_ref/doc/uid/10000144i)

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
