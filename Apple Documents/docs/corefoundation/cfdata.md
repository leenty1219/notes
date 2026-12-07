---
title: "CFData"
path: /documentation/corefoundation/cfdata
url: https://developer.apple.com/documentation/corefoundation/cfdata
kind: class
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFData

*Class*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CFData
```

## Overview

CFData and its derived mutable type, [`CFMutableData`](cfmutabledata.md), provide support for data objects, object-oriented wrappers for byte buffers. Data objects let simple allocated buffers (that is, data with no embedded pointers) take on the behavior of Core Foundation objects. CFData creates static data objects, and CFMutableData creates dynamic data objects. Data objects are typically used for raw data storage.

You use the [`CFDataCreate(_:_:_:)`](cfdatacreate(______)~d01546.md) and [`CFDataCreateCopy(_:_:)`](cfdatacreatecopy(____)~8a44a6.md) functions to create static data objects. These functions make a new copy of the supplied data. To create a data object that uses the supplied buffer instead of making a separate copy, use the [`CFDataCreateWithBytesNoCopy(_:_:_:_:)`](cfdatacreatewithbytesnocopy(________)~1d304c.md) function. You use the [`CFDataGetBytes(_:_:_:)`](cfdatagetbytes(______)~c29699.md) function to retrieve the bytes and the [`CFDataGetLength(_:)`](cfdatagetlength(__)~e830d9.md) function to get the length of the bytes.

CFData is “toll-free bridged” with its Cocoa Foundation counterpart, [`NSData`](../foundation/nsdata.md). What this means is that the Core Foundation type is interchangeable in function or method calls with the bridged Foundation object. In other words, in a method where you see an `NSData *` parameter, you can pass in a `CFDataRef`, and in a function where you see a `CFDataRef` parameter, you can pass in an `NSData` instance. This also applies to concrete subclasses of `NSData`. See [Toll-Free Bridged Types](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFDesignConcepts/Articles/tollFreeBridgedTypes.html#//apple_ref/doc/uid/TP40010677) for more information on toll-free bridging.

## Topics

### Creating a CFData Object

- [`CFDataCreate(_:_:_:)`](cfdatacreate(______)~d01546.md) — Creates an immutable CFData object using data copied from a specified byte buffer.
- [`CFDataCreateCopy(_:_:)`](cfdatacreatecopy(____)~8a44a6.md) — Creates an immutable copy of a CFData object.
- [`CFDataCreateWithBytesNoCopy(_:_:_:_:)`](cfdatacreatewithbytesnocopy(________)~1d304c.md) — Creates an immutable CFData object from an external (client-owned) byte buffer.

### Examining a CFData Object

- [`CFDataGetBytePtr(_:)`](cfdatagetbyteptr(__)~b95506.md) — Returns a read-only pointer to the bytes of a CFData object.
- [`CFDataGetBytes(_:_:_:)`](cfdatagetbytes(______)~c29699.md) — Copies the byte contents of a CFData object to an external buffer.
- [`CFDataGetLength(_:)`](cfdatagetlength(__)~e830d9.md) — Returns the number of bytes contained by a CFData object.
- [`CFDataFind(_:_:_:_:)`](cfdatafind(________)~0984f5.md) — Finds and returns the range within a data object of the first occurrence of the given data, within a given range, subject to any given options.

### Getting the CFData Type ID

- [`CFDataGetTypeID()`](cfdatagettypeid().md) — Returns the type identifier for the CFData opaque type.

### Data Types

- [`CFDataSearchFlags`](cfdatasearchflags.md) — A [`CFOptionFlags`](cfoptionflags.md) type for specifying options for searching.

## Relationships

### Inherited By

- [`CFMutableData`](cfmutabledata.md)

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
- [`CFDate`](cfdate.md)
- [`CFDateFormatter`](cfdateformatter.md)
- [`CFDictionary`](cfdictionary.md)
- [`CFError`](cferror.md)
- [`CFFileDescriptor`](cffiledescriptor.md)
