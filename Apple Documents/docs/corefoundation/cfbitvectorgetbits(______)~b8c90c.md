---
title: "CFBitVectorGetBits(_:_:_:)"
path: /documentation/corefoundation/cfbitvectorgetbits(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfbitvectorgetbits(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBitVectorGetBits(_:_:_:)

*Function*

Returns the bit values in a range of indices in a bit vector.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBitVectorGetBits(_ bv: CFBitVector!, _ range: CFRange, _ bytes: UnsafeMutablePointer<UInt8>!)
```

## Parameters

- `bv`: The bit vector to examine.
- `range`: The range of bit values to return.
- `bytes`: On return, contains the requested bit values from `bv`. This argument must point to enough memory to hold the number of bits requested. The requested bits are left-aligned with the first requested bit stored in the left-most, or most-significant, bit of the byte stream.

## See Also

### Getting Information About a Bit Vector

- [`CFBitVectorContainsBit(_:_:_:)`](cfbitvectorcontainsbit(______)~698991.md) — Returns whether a bit vector contains a particular bit value.
- [`CFBitVectorGetBitAtIndex(_:_:)`](cfbitvectorgetbitatindex(____)~a7b2e6.md) — Returns the bit value at a given index in a bit vector.
- [`CFBitVectorGetCount(_:)`](cfbitvectorgetcount(__)~5c2666.md) — Returns the number of bit values in a bit vector.
- [`CFBitVectorGetCountOfBit(_:_:_:)`](cfbitvectorgetcountofbit(______)~b57a4a.md) — Counts the number of times a certain bit value occurs within a range of bits in a bit vector.
- [`CFBitVectorGetFirstIndexOfBit(_:_:_:)`](cfbitvectorgetfirstindexofbit(______)~0b60e9.md) — Locates the first occurrence of a certain bit value within a range of bits in a bit vector.
- [`CFBitVectorGetLastIndexOfBit(_:_:_:)`](cfbitvectorgetlastindexofbit(______)~0bf0cb.md) — Locates the last occurrence of a certain bit value within a range of bits in a bit vector.
