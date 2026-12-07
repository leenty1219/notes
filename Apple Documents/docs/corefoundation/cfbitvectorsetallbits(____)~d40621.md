---
title: "CFBitVectorSetAllBits(_:_:)"
path: /documentation/corefoundation/cfbitvectorsetallbits(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfbitvectorsetallbits(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBitVectorSetAllBits(_:_:)

*Function*

Sets all bits in a bit vector to a particular value.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBitVectorSetAllBits(_ bv: CFMutableBitVector!, _ value: CFBit)
```

## Parameters

- `bv`: The bit vector to modify.
- `value`: The bit value to which to set all bits in `bv`.

## See Also

### Modifying a Bit Vector

- [`CFBitVectorFlipBitAtIndex(_:_:)`](cfbitvectorflipbitatindex(____)~945eee.md) — Flips a bit value in a bit vector.
- [`CFBitVectorFlipBits(_:_:)`](cfbitvectorflipbits(____)~583db3.md) — Flips a range of bit values in a bit vector.
- [`CFBitVectorSetBitAtIndex(_:_:_:)`](cfbitvectorsetbitatindex(______)~3adfad.md) — Sets the value of a particular bit in a bit vector.
- [`CFBitVectorSetBits(_:_:_:)`](cfbitvectorsetbits(______)~222c31.md) — Sets a range of bits in a bit vector to a particular value.
- [`CFBitVectorSetCount(_:_:)`](cfbitvectorsetcount(____)~094e25.md) — Changes the size of a mutable bit vector.
