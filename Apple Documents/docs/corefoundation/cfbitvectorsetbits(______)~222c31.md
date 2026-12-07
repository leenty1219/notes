---
title: "CFBitVectorSetBits(_:_:_:)"
path: /documentation/corefoundation/cfbitvectorsetbits(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfbitvectorsetbits(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBitVectorSetBits(_:_:_:)

*Function*

Sets a range of bits in a bit vector to a particular value.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBitVectorSetBits(_ bv: CFMutableBitVector!, _ range: CFRange, _ value: CFBit)
```

## Parameters

- `bv`: The bit vector to modify.
- `range`: The range of bits to set. The range must not exceed `0…N-1`, where `N` is the count of the vector.
- `value`: The bit value to which to set the range of bits.

## See Also

### Related Documentation

- [`CFBitVectorGetCount(_:)`](cfbitvectorgetcount(__)~5c2666.md) — Returns the number of bit values in a bit vector.

### Modifying a Bit Vector

- [`CFBitVectorFlipBitAtIndex(_:_:)`](cfbitvectorflipbitatindex(____)~945eee.md) — Flips a bit value in a bit vector.
- [`CFBitVectorFlipBits(_:_:)`](cfbitvectorflipbits(____)~583db3.md) — Flips a range of bit values in a bit vector.
- [`CFBitVectorSetAllBits(_:_:)`](cfbitvectorsetallbits(____)~d40621.md) — Sets all bits in a bit vector to a particular value.
- [`CFBitVectorSetBitAtIndex(_:_:_:)`](cfbitvectorsetbitatindex(______)~3adfad.md) — Sets the value of a particular bit in a bit vector.
- [`CFBitVectorSetCount(_:_:)`](cfbitvectorsetcount(____)~094e25.md) — Changes the size of a mutable bit vector.
