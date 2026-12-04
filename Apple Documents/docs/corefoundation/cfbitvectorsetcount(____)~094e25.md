---
title: "CFBitVectorSetCount(_:_:)"
path: /documentation/corefoundation/cfbitvectorsetcount(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfbitvectorsetcount(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBitVectorSetCount(_:_:)

*Function*

Changes the size of a mutable bit vector.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBitVectorSetCount(_ bv: CFMutableBitVector!, _ count: CFIndex)
```

## Parameters

- `bv`: The bit vector to modify.
- `count`: The new size for `bv`. If `count` is greater than the current size of `bv`, the additional bit values are set to `0`.

## Discussion

If `bv` was created with a fixed capacity, you cannot increase its size beyond that capacity.

## See Also

### Related Documentation

- [`CFBitVectorCreateMutable(_:_:)`](cfbitvectorcreatemutable(____)~e5db4c.md) — Creates a mutable bit vector.
- [`CFBitVectorCreateMutableCopy(_:_:_:)`](cfbitvectorcreatemutablecopy(______)~62cc12.md) — Creates a new mutable bit vector from a pre-existing bit vector.
- [`CFBitVectorGetCount(_:)`](cfbitvectorgetcount(__)~5c2666.md) — Returns the number of bit values in a bit vector.

### Modifying a Bit Vector

- [`CFBitVectorFlipBitAtIndex(_:_:)`](cfbitvectorflipbitatindex(____)~945eee.md) — Flips a bit value in a bit vector.
- [`CFBitVectorFlipBits(_:_:)`](cfbitvectorflipbits(____)~583db3.md) — Flips a range of bit values in a bit vector.
- [`CFBitVectorSetAllBits(_:_:)`](cfbitvectorsetallbits(____)~d40621.md) — Sets all bits in a bit vector to a particular value.
- [`CFBitVectorSetBitAtIndex(_:_:_:)`](cfbitvectorsetbitatindex(______)~3adfad.md) — Sets the value of a particular bit in a bit vector.
- [`CFBitVectorSetBits(_:_:_:)`](cfbitvectorsetbits(______)~222c31.md) — Sets a range of bits in a bit vector to a particular value.
