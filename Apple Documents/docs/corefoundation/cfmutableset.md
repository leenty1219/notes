---
title: "CFMutableSet"
path: /documentation/corefoundation/cfmutableset
url: https://developer.apple.com/documentation/corefoundation/cfmutableset
kind: class
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFMutableSet

*Class*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CFMutableSet
```

## Overview

CFMutableSet manages dynamic sets. The basic interface for managing sets is provided by [`CFSet`](cfset.md). CFMutableSet adds functions to modify the contents of a set.

You create a mutable set object using either the [`CFSetCreateMutable(_:_:_:)`](cfsetcreatemutable(______)~f0f53a.md) or [`CFSetCreateMutableCopy(_:_:_:)`](cfsetcreatemutablecopy(______)~5760d3.md) function.

CFMutableSet provides several functions for adding and removing values from a set. The [`CFSetAddValue(_:_:)`](cfsetaddvalue(____)~969c87.md) function adds a value to a set and [`CFSetRemoveValue(_:_:)`](cfsetremovevalue(____)~33a27b.md) removes a value from a set.

CFMutableSet is “toll-free bridged” with its Cocoa Foundation counterpart, [`NSMutableSet`](../foundation/nsmutableset.md). What this means is that the Core Foundation type is interchangeable in function or method calls with the bridged Foundation object. This means that in a method where you see an `NSMutableSet *` parameter, you can pass in a `CFMutableSetRef`, and in a function where you see a `CFMutableSetRef` parameter, you can pass in an NSMutableSet instance. This also applies to concrete subclasses of NSMutableSet. See [Toll-Free Bridged Types](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFDesignConcepts/Articles/tollFreeBridgedTypes.html#//apple_ref/doc/uid/TP40010677) for more information on toll-free bridging.

## Topics

### CFMutableSet Miscellaneous Functions

- [`CFSetAddValue(_:_:)`](cfsetaddvalue(____)~969c87.md) — Adds a value to a CFMutableSet object.
- [`CFSetCreateMutable(_:_:_:)`](cfsetcreatemutable(______)~f0f53a.md) — Creates an empty CFMutableSet object.
- [`CFSetCreateMutableCopy(_:_:_:)`](cfsetcreatemutablecopy(______)~5760d3.md) — Creates a new mutable set with the values from another set.
- [`CFSetRemoveAllValues(_:)`](cfsetremoveallvalues(__)~424ba1.md) — Removes all values from a CFMutableSet object.
- [`CFSetRemoveValue(_:_:)`](cfsetremovevalue(____)~33a27b.md) — Removes a value from a CFMutableSet object.
- [`CFSetReplaceValue(_:_:)`](cfsetreplacevalue(____)~b5ce9c.md) — Replaces a value in a CFMutableSet object.
- [`CFSetSetValue(_:_:)`](cfsetsetvalue(____)~2cf136.md) — Sets a value in a CFMutableSet object.

## Relationships

### Inherits From

- [`CFSet`](cfset.md)

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Related Documentation

- [Collections Programming Topics for Core Foundation](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFCollections/CFCollections.html#//apple_ref/doc/uid/10000124i)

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
