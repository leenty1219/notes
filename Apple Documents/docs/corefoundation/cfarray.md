---
title: "CFArray"
path: /documentation/corefoundation/cfarray
url: https://developer.apple.com/documentation/corefoundation/cfarray
kind: class
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFArray

*Class*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CFArray
```

## Overview

CFArray and its derived mutable type, [`CFMutableArray`](cfmutablearray.md), manage ordered collections of values called arrays. CFArray creates static arrays and CFMutableArray creates dynamic arrays.

You create a static array object using either the [`CFArrayCreate(_:_:_:_:)`](cfarraycreate(________)~9ae819.md) or [`CFArrayCreateCopy(_:_:)`](cfarraycreatecopy(____)~9e7f2c.md) function. These functions return an array containing the values you pass in as arguments. (Note that arrays can’t contain `NULL` pointers; in most cases, though, you can use the [`kCFNull`](kcfnull.md) constant instead.) Values are not copied but retained using the retain callback provided when an array was created. Similarly, when a value is removed from an array, it is released using the release callback.

CFArray’s two primitive functions [`CFArrayGetCount(_:)`](cfarraygetcount(__)~3dd5f6.md) and [`CFArrayGetValueAtIndex(_:_:)`](cfarraygetvalueatindex(____)~f43f95.md) provide the basis for all other functions in its interface. The [`CFArrayGetCount(_:)`](cfarraygetcount(__)~3dd5f6.md) function returns the number of elements in an array; [`CFArrayGetValueAtIndex(_:_:)`](cfarraygetvalueatindex(____)~f43f95.md) gives you access to an array’s elements by index, with index values starting at 0.

A number of CFArray functions allow you to operate over a range of values in an array, for example [`CFArrayApplyFunction(_:_:_:_:)`](cfarrayapplyfunction(________)~e41a6d.md) lets you apply a function to values in an array, and [`CFArrayBSearchValues(_:_:_:_:_:)`](cfarraybsearchvalues(__________)~85161f.md) searches an array for the value that matches its parameter. Recall that a range is defined as `{start, length}`, therefore to operate over the entire array the range you supply should be `{0, N}` (where `N` is the count of the array).

CFArray is “toll-free bridged” with its Cocoa Foundation counterpart, [`NSArray`](../foundation/nsarray.md). This means that the Core Foundation type is interchangeable in function or method calls with the bridged Foundation object. Therefore, in a method where you see an `NSArray *` parameter, you can pass in a `CFArrayRef`, and in a function where you see a `CFArrayRef` parameter, you can pass in an NSArray instance. This also applies to concrete subclasses of NSArray. See [Toll-Free Bridged Types](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFDesignConcepts/Articles/tollFreeBridgedTypes.html#//apple_ref/doc/uid/TP40010677) for more information on toll-free bridging.

## Topics

### Creating an Array

- [`CFArrayCreate(_:_:_:_:)`](cfarraycreate(________)~9ae819.md) — Creates a new immutable array with the given values.
- [`CFArrayCreateCopy(_:_:)`](cfarraycreatecopy(____)~9e7f2c.md) — Creates a new immutable array with the values from another array.

### Examining an Array

- [`CFArrayBSearchValues(_:_:_:_:_:)`](cfarraybsearchvalues(__________)~85161f.md) — Searches an array for a value using a binary search algorithm.
- [`CFArrayContainsValue(_:_:_:)`](cfarraycontainsvalue(______)~a76046.md) — Reports whether or not a value is in an array.
- [`CFArrayGetCount(_:)`](cfarraygetcount(__)~3dd5f6.md) — Returns the number of values currently in an array.
- [`CFArrayGetCountOfValue(_:_:_:)`](cfarraygetcountofvalue(______)~e948c8.md) — Counts the number of times a given value occurs in an array.
- [`CFArrayGetFirstIndexOfValue(_:_:_:)`](cfarraygetfirstindexofvalue(______)~c4682f.md) — Searches an array forward for a value.
- [`CFArrayGetLastIndexOfValue(_:_:_:)`](cfarraygetlastindexofvalue(______)~903bd5.md) — Searches an array backward for a value.
- [`CFArrayGetValues(_:_:_:)`](cfarraygetvalues(______)~7613ed.md) — Fills a buffer with values from an array.
- [`CFArrayGetValueAtIndex(_:_:)`](cfarraygetvalueatindex(____)~f43f95.md) — Retrieves a value at a given index.

### Applying a Function to Elements

- [`CFArrayApplyFunction(_:_:_:_:)`](cfarrayapplyfunction(________)~e41a6d.md) — Calls a function once for each element in range in an array.

### Getting the CFArray Type ID

- [`CFArrayGetTypeID()`](cfarraygettypeid().md) — Returns the type identifier for the CFArray opaque type.

### Callbacks

- [`CFArrayApplierFunction`](cfarrayapplierfunction.md) — Prototype of a callback function that may be applied to every value in an array.
- [`CFArrayCopyDescriptionCallBack`](cfarraycopydescriptioncallback.md) — Prototype of a callback function used to get a description of a value in an array.
- [`CFArrayEqualCallBack`](cfarrayequalcallback.md) — Prototype of a callback function used to determine if two values in an array are equal.
- [`CFArrayReleaseCallBack`](cfarrayreleasecallback.md) — Prototype of a callback function used to release a value before it’s removed from an array.
- [`CFArrayRetainCallBack`](cfarrayretaincallback.md) — Prototype of a callback function used to retain a value being added to an array.

### Data Types

- [`CFArrayCallBacks`](cfarraycallbacks.md) — Structure containing the callbacks of a CFArray.

### Constants

- [Predefined Callback Structures](predefined-callback-structures.md) — CFArray provides a predefined callback structure appropriate for use when the values in a CFArray are all CFType-derived objects.

## Relationships

### Inherited By

- [`CFMutableArray`](cfmutablearray.md)

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Related Documentation

- [Property List Programming Topics for Core Foundation](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFPropertyLists/CFPropertyLists.html#//apple_ref/doc/uid/10000130i)
- [Collections Programming Topics for Core Foundation](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFCollections/CFCollections.html#//apple_ref/doc/uid/10000124i)

### Opaque Types

- [`CFAllocator`](cfallocator.md)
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
- [`CFFileDescriptor`](cffiledescriptor.md)
