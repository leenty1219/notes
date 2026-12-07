---
title: "CFMutableBag"
path: /documentation/corefoundation/cfmutablebag
url: https://developer.apple.com/documentation/corefoundation/cfmutablebag
kind: class
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFMutableBag

*Class*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CFMutableBag
```

## Overview

CFMutableBag manages dynamic bags. The basic interface for managing bags is provided by [`CFBag`](cfbag.md). CFMutableBag adds functions to modify the contents of a bag.

You create a mutable bag object using either the [`CFBagCreateMutable(_:_:_:)`](cfbagcreatemutable(______)~d6320c.md) or [`CFBagCreateMutableCopy(_:_:_:)`](cfbagcreatemutablecopy(______)~dfa07d.md) function.

CFMutableBag provides several functions for adding and removing values from a bag. The [`CFBagAddValue(_:_:)`](cfbagaddvalue(____)~6dec2d.md) function adds a value to a bag and [`CFBagRemoveValue(_:_:)`](cfbagremovevalue(____)~3e9a6a.md) removes values from a bag.

## Topics

### Creating a Mutable Bag

- [`CFBagCreateMutable(_:_:_:)`](cfbagcreatemutable(______)~d6320c.md) — Creates a new empty mutable bag.
- [`CFBagCreateMutableCopy(_:_:_:)`](cfbagcreatemutablecopy(______)~dfa07d.md) — Creates a new mutable bag with the values from another bag.

### Modifying a Mutable Bag

- [`CFBagAddValue(_:_:)`](cfbagaddvalue(____)~6dec2d.md) — Adds a value to a mutable bag.
- [`CFBagRemoveAllValues(_:)`](cfbagremoveallvalues(__)~000bf9.md) — Removes all values from a mutable bag.
- [`CFBagRemoveValue(_:_:)`](cfbagremovevalue(____)~3e9a6a.md) — Removes a value from a mutable bag.
- [`CFBagReplaceValue(_:_:)`](cfbagreplacevalue(____)~65b4ee.md) — Replaces a value in a mutable bag.
- [`CFBagSetValue(_:_:)`](cfbagsetvalue(____)~f3e797.md) — Sets a value in a mutable bag.

## Relationships

### Inherits From

- [`CFBag`](cfbag.md)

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
