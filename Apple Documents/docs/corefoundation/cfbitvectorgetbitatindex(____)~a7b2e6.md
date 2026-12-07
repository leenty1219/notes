---
title: "CFBitVectorGetBitAtIndex(_:_:)"
path: /documentation/corefoundation/cfbitvectorgetbitatindex(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfbitvectorgetbitatindex(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBitVectorGetBitAtIndex(_:_:)

*Function*

Returns the bit value at a given index in a bit vector.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBitVectorGetBitAtIndex(_ bv: CFBitVector!, _ idx: CFIndex) -> CFBit
```

## Parameters

- `bv`: The bit vector to examine.
- `idx`: The index of the bit value in `bv` to return.

## Return Value

The bit value at index `idx` in `bv`.

## See Also

### Getting Information About a Bit Vector

- [`CFBitVectorContainsBit(_:_:_:)`](cfbitvectorcontainsbit(______)~698991.md) — Returns whether a bit vector contains a particular bit value.
- [`CFBitVectorGetBits(_:_:_:)`](cfbitvectorgetbits(______)~b8c90c.md) — Returns the bit values in a range of indices in a bit vector.
- [`CFBitVectorGetCount(_:)`](cfbitvectorgetcount(__)~5c2666.md) — Returns the number of bit values in a bit vector.
- [`CFBitVectorGetCountOfBit(_:_:_:)`](cfbitvectorgetcountofbit(______)~b57a4a.md) — Counts the number of times a certain bit value occurs within a range of bits in a bit vector.
- [`CFBitVectorGetFirstIndexOfBit(_:_:_:)`](cfbitvectorgetfirstindexofbit(______)~0b60e9.md) — Locates the first occurrence of a certain bit value within a range of bits in a bit vector.
- [`CFBitVectorGetLastIndexOfBit(_:_:_:)`](cfbitvectorgetlastindexofbit(______)~0bf0cb.md) — Locates the last occurrence of a certain bit value within a range of bits in a bit vector.
