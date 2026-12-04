---
title: "CFMutableCharacterSet"
path: /documentation/corefoundation/cfmutablecharacterset
url: https://developer.apple.com/documentation/corefoundation/cfmutablecharacterset
kind: class
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFMutableCharacterSet

*Class*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CFMutableCharacterSet
```

## Overview

CFMutableCharacterSet manages dynamic character sets. The basic interface for managing character sets is provided by [`CFCharacterSet`](cfcharacterset.md). CFMutableCharacterSet adds functions to modify the contents of a character set.

You create a mutable character set object using either the [`CFCharacterSetCreateMutable(_:)`](cfcharactersetcreatemutable(__)~fe7a32.md) or [`CFCharacterSetCreateMutableCopy(_:_:)`](cfcharactersetcreatemutablecopy(____)~da8e0a.md) function.

CFMutableCharacterSet is “toll-free bridged” with its Cocoa Foundation counterpart, [`NSMutableCharacterSet`](../foundation/nsmutablecharacterset.md). This means that the Core Foundation type is interchangeable in function or method calls with the bridged Foundation object. Therefore, in a method where you see an `NSMutableCharacterSet *` parameter, you can pass in a `CFMutableCharacterSetRef`, and in a function where you see a `CFMutableCharacterSetRef` parameter, you can pass in an NSMutableCharacterSet instance. This capability also applies to concrete subclasses of NSMutableCharacterSet. See [Toll-Free Bridged Types](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFDesignConcepts/Articles/tollFreeBridgedTypes.html#//apple_ref/doc/uid/TP40010677) for more information on toll-free bridging.

## Topics

### Creating a Mutable Character Set

- [`CFCharacterSetCreateMutable(_:)`](cfcharactersetcreatemutable(__)~fe7a32.md) — Creates a new empty mutable character set.
- [`CFCharacterSetCreateMutableCopy(_:_:)`](cfcharactersetcreatemutablecopy(____)~da8e0a.md) — Creates a new mutable character set with the values from another character set.

### Adding Characters

- [`CFCharacterSetAddCharactersInRange(_:_:)`](cfcharactersetaddcharactersinrange(____)~bd5c66.md) — Adds a given range to a character set.
- [`CFCharacterSetAddCharactersInString(_:_:)`](cfcharactersetaddcharactersinstring(____)~1fdd20.md) — Adds the characters in a given string to a character set.

### Removing Characters

- [`CFCharacterSetRemoveCharactersInRange(_:_:)`](cfcharactersetremovecharactersinrange(____)~2f8d83.md) — Removes a given range of Unicode characters from a character set.
- [`CFCharacterSetRemoveCharactersInString(_:_:)`](cfcharactersetremovecharactersinstring(____)~e9413f.md) — Removes the characters in a given string from a character set.

### Logical Operations

- [`CFCharacterSetIntersect(_:_:)`](cfcharactersetintersect(____)~9dd483.md) — Forms an intersection of two character sets.
- [`CFCharacterSetInvert(_:)`](cfcharactersetinvert(__)~7a0c4f.md) — Inverts the content of a given character set.
- [`CFCharacterSetUnion(_:_:)`](cfcharactersetunion(____)~b16648.md) — Forms the union of two character sets.

## Relationships

### Inherits From

- [`CFCharacterSet`](cfcharacterset.md)

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Related Documentation

- [String Programming Guide for Core Foundation](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFStrings/introCFStrings.html#//apple_ref/doc/uid/10000131i)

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
