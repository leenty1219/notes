---
title: "CFMutableBitVector"
path: /documentation/corefoundation/cfmutablebitvector
url: https://developer.apple.com/documentation/corefoundation/cfmutablebitvector
kind: class
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFMutableBitVector

*Class*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CFMutableBitVector
```

## Overview

CFMutableBitVector objects manage dynamic bit vectors. The basic interface for managing bit vectors is provided by [`CFBitVector`](cfbitvector.md). CFMutableBitVector adds functions to modify the contents of a bit vector.

You create a mutable bit vector object using either the [`CFBitVectorCreateMutable(_:_:)`](cfbitvectorcreatemutable(____)~e5db4c.md) or [`CFBitVectorCreateMutableCopy(_:_:_:)`](cfbitvectorcreatemutablecopy(______)~62cc12.md) function. You add to and remove from a bit vector by altering the size of the bit vector with the [`CFBitVectorSetCount(_:_:)`](cfbitvectorsetcount(____)~094e25.md) function

## Topics

### Creating a CFMutableBitVector Object

- [`CFBitVectorCreateMutable(_:_:)`](cfbitvectorcreatemutable(____)~e5db4c.md) — Creates a mutable bit vector.
- [`CFBitVectorCreateMutableCopy(_:_:_:)`](cfbitvectorcreatemutablecopy(______)~62cc12.md) — Creates a new mutable bit vector from a pre-existing bit vector.

### Modifying a Bit Vector

- [`CFBitVectorFlipBitAtIndex(_:_:)`](cfbitvectorflipbitatindex(____)~945eee.md) — Flips a bit value in a bit vector.
- [`CFBitVectorFlipBits(_:_:)`](cfbitvectorflipbits(____)~583db3.md) — Flips a range of bit values in a bit vector.
- [`CFBitVectorSetAllBits(_:_:)`](cfbitvectorsetallbits(____)~d40621.md) — Sets all bits in a bit vector to a particular value.
- [`CFBitVectorSetBitAtIndex(_:_:_:)`](cfbitvectorsetbitatindex(______)~3adfad.md) — Sets the value of a particular bit in a bit vector.
- [`CFBitVectorSetBits(_:_:_:)`](cfbitvectorsetbits(______)~222c31.md) — Sets a range of bits in a bit vector to a particular value.
- [`CFBitVectorSetCount(_:_:)`](cfbitvectorsetcount(____)~094e25.md) — Changes the size of a mutable bit vector.

## Relationships

### Inherits From

- [`CFBitVector`](cfbitvector.md)

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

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
