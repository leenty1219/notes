---
title: "CFBitVectorSetBitAtIndex(_:_:_:)"
path: /documentation/corefoundation/cfbitvectorsetbitatindex(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfbitvectorsetbitatindex(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBitVectorSetBitAtIndex(_:_:_:)

*Function*

Sets the value of a particular bit in a bit vector.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBitVectorSetBitAtIndex(_ bv: CFMutableBitVector!, _ idx: CFIndex, _ value: CFBit)
```

## Parameters

- `bv`: The bit vector to modify.
- `idx`: The index of the bit value to set. The index must be in the range `0…N-1`, where `N` is the count of the vector.
- `value`: The bit value to which to set the bit at index `idx`.

## See Also

### Related Documentation

- [`CFBitVectorGetCount(_:)`](cfbitvectorgetcount(__)~5c2666.md) — Returns the number of bit values in a bit vector.

### Modifying a Bit Vector

- [`CFBitVectorFlipBitAtIndex(_:_:)`](cfbitvectorflipbitatindex(____)~945eee.md) — Flips a bit value in a bit vector.
- [`CFBitVectorFlipBits(_:_:)`](cfbitvectorflipbits(____)~583db3.md) — Flips a range of bit values in a bit vector.
- [`CFBitVectorSetAllBits(_:_:)`](cfbitvectorsetallbits(____)~d40621.md) — Sets all bits in a bit vector to a particular value.
- [`CFBitVectorSetBits(_:_:_:)`](cfbitvectorsetbits(______)~222c31.md) — Sets a range of bits in a bit vector to a particular value.
- [`CFBitVectorSetCount(_:_:)`](cfbitvectorsetcount(____)~094e25.md) — Changes the size of a mutable bit vector.
