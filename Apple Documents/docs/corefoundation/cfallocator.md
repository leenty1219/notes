---
title: "CFAllocator"
path: /documentation/corefoundation/cfallocator
url: https://developer.apple.com/documentation/corefoundation/cfallocator
kind: class
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFAllocator

*Class*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CFAllocator
```

## Overview

CFAllocator is an opaque type that allocates and deallocates memory for you. You never have to allocate, reallocate, or deallocate memory directly for Core Foundation objects—and rarely should you. You pass CFAllocator objects into functions that create objects; these functions have “Create” embedded in their names, for example, `CFStringCreateWithPascalString`. The creation functions use the allocators to allocate memory for the objects they create.

## Topics

### Creating an Allocator

- [`CFAllocatorCreate(_:_:)`](cfallocatorcreate(____)~62cc3b.md) — Creates an allocator object.

### Managing Memory with an Allocator

- [`CFAllocatorAllocate(_:_:_:)`](cfallocatorallocate(______)~d5918d.md) — Allocates memory using the specified allocator.
- [`CFAllocatorDeallocate(_:_:)`](cfallocatordeallocate(____)~31035d.md) — Deallocates a block of memory with a given allocator.
- [`CFAllocatorGetPreferredSizeForSize(_:_:_:)`](cfallocatorgetpreferredsizeforsize(______)~122326.md) — Obtains the number of bytes likely to be allocated upon a specific request.
- [`CFAllocatorReallocate(_:_:_:_:)`](cfallocatorreallocate(________)~4895a3.md) — Reallocates memory using the specified allocator.

### Getting and Setting the Default Allocator

- [`CFAllocatorGetDefault()`](cfallocatorgetdefault().md) — Gets the default allocator object for the current thread.
- [`CFAllocatorSetDefault(_:)`](cfallocatorsetdefault(__)~969b98.md) — Sets the given allocator as the default for the current thread.

### Getting an Allocator’s Context

- [`CFAllocatorGetContext(_:_:)`](cfallocatorgetcontext(____)~6650e2.md) — Obtains the context of the specified allocator or of the default allocator.

### Getting the CFAllocator Type ID

- [`CFAllocatorGetTypeID()`](cfallocatorgettypeid().md) — Returns the type identifier for the CFAllocator opaque type.

### Callbacks

- [`CFAllocatorAllocateCallBack`](cfallocatorallocatecallback.md) — A prototype for a function callback that allocates memory of a requested size.
- [`CFAllocatorCopyDescriptionCallBack`](cfallocatorcopydescriptioncallback.md) — A prototype for a function callback that provides a description of the specified data.
- [`CFAllocatorDeallocateCallBack`](cfallocatordeallocatecallback.md) — A prototype for a function callback that deallocates a block of memory.
- [`CFAllocatorPreferredSizeCallBack`](cfallocatorpreferredsizecallback.md) — A prototype for a function callback that gives the size of memory likely to be allocated, given a certain request.
- [`CFAllocatorReallocateCallBack`](cfallocatorreallocatecallback.md) — A prototype for a function callback that reallocates memory of a requested size for an existing block of memory.
- [`CFAllocatorReleaseCallBack`](cfallocatorreleasecallback.md) — A prototype for a function callback that releases the given data.
- [`CFAllocatorRetainCallBack`](cfallocatorretaincallback.md) — A prototype for a function callback that retains the given data.

### Data Types

- [`CFAllocatorContext`](cfallocatorcontext.md) — A structure that defines the context or operating environment for an allocator (CFAllocator) object. Every Core Foundation allocator object must have a context defined for it.

### Constants

- [Predefined Allocators](predefined-allocators.md) — CFAllocator provides the following predefined allocators. In general, you should use `kCFAllocatorDefault` unless one of the special circumstances exist below.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Related Documentation

- [Memory Management Programming Guide for Core Foundation](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/CFMemoryMgmt.html#//apple_ref/doc/uid/10000127i)

### Opaque Types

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
- [`CFFileDescriptor`](cffiledescriptor.md)
