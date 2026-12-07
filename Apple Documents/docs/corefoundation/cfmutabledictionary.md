---
title: "CFMutableDictionary"
path: /documentation/corefoundation/cfmutabledictionary
url: https://developer.apple.com/documentation/corefoundation/cfmutabledictionary
kind: class
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFMutableDictionary

*Class*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CFMutableDictionary
```

## Overview

CFMutableDictionary manages dynamic dictionaries. The basic interface for managing dictionaries is provided by [`CFDictionary`](cfdictionary.md). CFMutableDictionary adds functions to modify the contents of a dictionary.

You create a mutable dictionary object using either the [`CFDictionaryCreateMutable(_:_:_:_:)`](cfdictionarycreatemutable(________)~f715e6.md) or [`CFDictionaryCreateMutableCopy(_:_:_:)`](cfdictionarycreatemutablecopy(______)~191404.md) function. You can add key-value pairs using the [`CFDictionaryAddValue(_:_:_:)`](cfdictionaryaddvalue(______)~c8ae93.md) and [`CFDictionarySetValue(_:_:_:)`](cfdictionarysetvalue(______)~751842.md) functions. When adding key-value pairs to a dictionary, the keys and values are not copied—they are retained so they are not invalidated before the dictionary is deallocated. You can remove key-value pairs using the [`CFDictionaryRemoveValue(_:_:)`](cfdictionaryremovevalue(____)~426751.md) function. When removing key-value pairs from a dictionary, the keys and values are released.

CFMutableDictionary is “toll-free bridged” with its Cocoa Foundation counterpart, [`NSMutableDictionary`](../foundation/nsmutabledictionary.md). What this means is that the Core Foundation type is interchangeable in function or method calls with the bridged Foundation object. This means that in a method where you see an `NSMutableDictionary *` parameter, you can pass in a `CFMutableDictionaryRef`, and in a function where you see a `CFMutableDictionaryRef` parameter, you can pass in an NSMutableDictionary instance. This also applies to concrete subclasses of NSMutableDictionary. See [Toll-Free Bridged Types](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFDesignConcepts/Articles/tollFreeBridgedTypes.html#//apple_ref/doc/uid/TP40010677) for more information on toll-free bridging.

## Topics

### Creating a Mutable Dictionary

- [`CFDictionaryCreateMutable(_:_:_:_:)`](cfdictionarycreatemutable(________)~f715e6.md) — Creates a new mutable dictionary.
- [`CFDictionaryCreateMutableCopy(_:_:_:)`](cfdictionarycreatemutablecopy(______)~191404.md) — Creates a new mutable dictionary with the key-value pairs from another dictionary.

### Modifying a Dictionary

- [`CFDictionaryAddValue(_:_:_:)`](cfdictionaryaddvalue(______)~c8ae93.md) — Adds a key-value pair to a dictionary if the specified key is not already present.
- [`CFDictionaryRemoveAllValues(_:)`](cfdictionaryremoveallvalues(__)~392434.md) — Removes all the key-value pairs from a dictionary, making it empty.
- [`CFDictionaryRemoveValue(_:_:)`](cfdictionaryremovevalue(____)~426751.md) — Removes a key-value pair.
- [`CFDictionaryReplaceValue(_:_:_:)`](cfdictionaryreplacevalue(______)~3dc71e.md) — Replaces a value corresponding to a given key.
- [`CFDictionarySetValue(_:_:_:)`](cfdictionarysetvalue(______)~751842.md) — Sets the value corresponding to a given key.

## Relationships

### Inherits From

- [`CFDictionary`](cfdictionary.md)

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Related Documentation

- [Property List Programming Topics for Core Foundation](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFPropertyLists/CFPropertyLists.html#//apple_ref/doc/uid/10000130i)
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
