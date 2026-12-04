---
title: "CFBoolean"
path: /documentation/corefoundation/cfboolean
url: https://developer.apple.com/documentation/corefoundation/cfboolean
kind: class
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBoolean

*Class*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CFBoolean
```

## Overview

CFBoolean objects are used to wrap boolean values for use in Core Foundation property lists and collection types.

## Topics

### CFBoolean Miscellaneous Functions

- [`CFBooleanGetTypeID()`](cfbooleangettypeid().md) — Returns the Core Foundation type identifier for the CFBoolean opaque type.
- [`CFBooleanGetValue(_:)`](cfbooleangetvalue(__)~20ab1b.md) — Returns the value of a CFBoolean object as a standard C type `Boolean`.

### Constants

- [Boolean Values](boolean-values.md) — CFBoolean evaluates to either true or false values where `kCFBooleanTrue` is the true, and `kCFBooleanFalse` is the false value.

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
- [`CFBundle`](cfbundle.md)
- [`CFCalendar`](cfcalendar.md)
- [`CFCharacterSet`](cfcharacterset.md)
- [`CFData`](cfdata.md)
- [`CFDate`](cfdate.md)
- [`CFDateFormatter`](cfdateformatter.md)
- [`CFDictionary`](cfdictionary.md)
- [`CFError`](cferror.md)
- [`CFFileDescriptor`](cffiledescriptor.md)
