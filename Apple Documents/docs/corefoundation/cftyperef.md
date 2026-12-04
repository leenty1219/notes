---
title: "CFTypeRef"
path: /documentation/corefoundation/cftyperef
url: https://developer.apple.com/documentation/corefoundation/cftyperef
kind: typealias
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFTypeRef

*Type Alias*

An untyped “generic” reference to any Core Foundation object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CFTypeRef = AnyObject
```

## Discussion

All other Core Foundation opaque types derive from `CFTypeRef`. The functions, callbacks, data types, and constants defined for CFType can be used by any derived opaque type. Hence, `CFTypeRef` functions are referred to as “polymorphic functions.” You use `CFTypeRef` functions to retain and release objects, to compare and inspect objects, get descriptions of objects and opaque types, and to get object allocators.

## Topics

### Memory Management

- [`CFGetAllocator(_:)`](cfgetallocator(__)~87f604.md) — Returns the allocator used to allocate a Core Foundation object.
- [`CFGetRetainCount(_:)`](cfgetretaincount(__)~5593bf.md) — Returns the reference count of a Core Foundation object.

### Determining Equality

- [`CFEqual(_:_:)`](cfequal(____)~77aad6.md) — Determines whether two Core Foundation objects are considered equal.

### Hashing

- [`CFHash(_:)`](cfhash(__)~1e7c76.md) — Returns a code that can be used to identify an object in a hashing structure.

### Miscellaneous Functions

- [`CFCopyDescription(_:)`](cfcopydescription(__)~99a32c.md) — Returns a textual description of a Core Foundation object.
- [`CFCopyTypeIDDescription(_:)`](cfcopytypeiddescription(__)~7003f3.md) — Returns a textual description of a Core Foundation type, as identified by its type ID, which can be used when debugging.
- [`CFGetTypeID(_:)`](cfgettypeid(__)~c919b5.md) — Returns the unique identifier of an opaque type to which a Core Foundation object belongs.
- [`CFShow(_:)`](cfshow(__)~ea56a6.md) — Prints a description of a Core Foundation object to stderr.

### Data Types

- [`CFHashCode`](cfhashcode.md) — A type for hash codes returned by the `CFHash` function.
- [`CFTypeID`](cftypeid.md) — A type for unique, constant integer values that identify particular Core Foundation opaque types.

## See Also

### Related Documentation

- [Memory Management Programming Guide for Core Foundation](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/CFMemoryMgmt.html#//apple_ref/doc/uid/10000127i)
- [Core Foundation Design Concepts](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFDesignConcepts/CFDesignConcepts.html#//apple_ref/doc/uid/10000122i)

### Data Types

- [`CFAllocatorTypeID`](cfallocatortypeid.md)
- [`CFCalendarIdentifier`](cfcalendaridentifier.md)
- [`CFDateFormatterKey`](cfdateformatterkey.md)
- [`CFErrorDomain`](cferrordomain.md)
- [`CFLocaleIdentifier`](cflocaleidentifier.md)
- [`CFLocaleKey`](cflocalekey.md)
- [`CFNotificationName`](cfnotificationname.md)
- [`CFNumberFormatterKey`](cfnumberformatterkey.md)
- [`CFRunLoopMode`](cfrunloopmode.md)
- [`CFStreamPropertyKey`](cfstreampropertykey.md)
