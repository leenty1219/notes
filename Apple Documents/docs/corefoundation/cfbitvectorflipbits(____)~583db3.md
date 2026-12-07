---
title: "CFBitVectorFlipBits(_:_:)"
path: /documentation/corefoundation/cfbitvectorflipbits(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfbitvectorflipbits(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBitVectorFlipBits(_:_:)

*Function*

Flips a range of bit values in a bit vector.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBitVectorFlipBits(_ bv: CFMutableBitVector!, _ range: CFRange)
```

## Parameters

- `bv`: The bit vector to modify.
- `range`: The range of bit values in `bv` to flip. The range must not exceed `0…N-1`, where `N` is the count of the vector.

## See Also

### Related Documentation

- [`CFBitVectorGetCount(_:)`](cfbitvectorgetcount(__)~5c2666.md) — Returns the number of bit values in a bit vector.

### Modifying a Bit Vector

- [`CFBitVectorFlipBitAtIndex(_:_:)`](cfbitvectorflipbitatindex(____)~945eee.md) — Flips a bit value in a bit vector.
- [`CFBitVectorSetAllBits(_:_:)`](cfbitvectorsetallbits(____)~d40621.md) — Sets all bits in a bit vector to a particular value.
- [`CFBitVectorSetBitAtIndex(_:_:_:)`](cfbitvectorsetbitatindex(______)~3adfad.md) — Sets the value of a particular bit in a bit vector.
- [`CFBitVectorSetBits(_:_:_:)`](cfbitvectorsetbits(______)~222c31.md) — Sets a range of bits in a bit vector to a particular value.
- [`CFBitVectorSetCount(_:_:)`](cfbitvectorsetcount(____)~094e25.md) — Changes the size of a mutable bit vector.
