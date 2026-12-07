---
title: "CFBinaryHeap"
path: /documentation/corefoundation/cfbinaryheap
url: https://developer.apple.com/documentation/corefoundation/cfbinaryheap
kind: class
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBinaryHeap

*Class*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CFBinaryHeap
```

## Overview

`CFBinaryHeap` implements a container that stores values sorted using a binary search algorithm. All binary heaps are mutable; there is not a separate immutable variety. Binary heaps can be useful as priority queues.

## Topics

### CFBinaryHeap Miscellaneous Functions

- [`CFBinaryHeapAddValue(_:_:)`](cfbinaryheapaddvalue(____)~5349d2.md) — Adds a value to a binary heap.
- [`CFBinaryHeapApplyFunction(_:_:_:)`](cfbinaryheapapplyfunction(______)~ab9e7b.md) — Iteratively applies a function to all the values in a binary heap.
- [`CFBinaryHeapContainsValue(_:_:)`](cfbinaryheapcontainsvalue(____)~03820a.md) — Returns whether a given value is in a binary heap.
- [`CFBinaryHeapCreate(_:_:_:_:)`](cfbinaryheapcreate(________)~a4db2f.md) — Creates a new mutable or fixed-mutable binary heap.
- [`CFBinaryHeapCreateCopy(_:_:_:)`](cfbinaryheapcreatecopy(______)~4e8dbf.md) — Creates a new mutable or fixed-mutable binary heap with the values from a pre-existing binary heap.
- [`CFBinaryHeapGetCount(_:)`](cfbinaryheapgetcount(__)~fc5a72.md) — Returns the number of values currently in a binary heap.
- [`CFBinaryHeapGetCountOfValue(_:_:)`](cfbinaryheapgetcountofvalue(____)~2c1f52.md) — Counts the number of times a given value occurs in a binary heap.
- [`CFBinaryHeapGetMinimum(_:)`](cfbinaryheapgetminimum(__)~a600fd.md) — Returns the minimum value in a binary heap.
- [`CFBinaryHeapGetMinimumIfPresent(_:_:)`](cfbinaryheapgetminimumifpresent(____)~433ed1.md) — Returns the minimum value in a binary heap, if present.
- [`CFBinaryHeapGetTypeID()`](cfbinaryheapgettypeid().md) — Returns the type identifier of the `CFBinaryHeap` opaque type.
- [`CFBinaryHeapGetValues(_:_:)`](cfbinaryheapgetvalues(____)~e78767.md) — Copies all the values from a binary heap into a sorted C array.
- [`CFBinaryHeapRemoveAllValues(_:)`](cfbinaryheapremoveallvalues(__)~884db7.md) — Removes all values from a binary heap, making it empty.
- [`CFBinaryHeapRemoveMinimumValue(_:)`](cfbinaryheapremoveminimumvalue(__)~143b1a.md) — Removes the minimum value from a binary heap.

### Callbacks

- [`CFBinaryHeapApplierFunction`](cfbinaryheapapplierfunction.md) — Callback function used to apply a function to all members of a binary heap.
- [`compare`](cfbinaryheapcallbacks/compare.md) — The callback used to compare values in the binary heap in some operations. This field cannot be `NULL`.
- [`copyDescription`](cfbinaryheapcallbacks/copydescription.md) — Callback function used to get a description of a value in a binary heap.
- [`release`](cfbinaryheapcallbacks/release.md) — Callback function used to release a value before it is removed from a binary heap.
- [`retain`](cfbinaryheapcallbacks/retain.md) — Callback function used to retain a value being added to a binary heap.
- [`version`](cfbinaryheapcallbacks/version.md) — The version number of the structure type being passed in as a parameter to the `CFBinaryHeap` creation functions. This structure is version `0`.

### Data Types

- [`CFBinaryHeapCallBacks`](cfbinaryheapcallbacks.md) — Structure containing the callbacks for values for a `CFBinaryHeap` object.
- [`CFBinaryHeapCompareContext`](cfbinaryheapcomparecontext.md) — Not used.

### Constants

- [Predefined Callback Structures](cfbinaryheap-predefined-callback-structures.md) — `CFBinaryHeap` provides some predefined callbacks for your convenience.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Related Documentation

- [Collections Programming Topics](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Collections/Collections.html#//apple_ref/doc/uid/10000034i)

### Opaque Types

- [`CFAllocator`](cfallocator.md)
- [`CFArray`](cfarray.md)
- [`CFAttributedString`](cfattributedstring.md)
- [`CFBag`](cfbag.md)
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
- [`CFFileDescriptor`](cffiledescriptor.md)
