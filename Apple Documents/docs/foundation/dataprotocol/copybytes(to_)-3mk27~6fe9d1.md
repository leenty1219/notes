---
title: "copyBytes(to:)"
path: /documentation/foundation/dataprotocol/copybytes(to:)-3mk27
url: https://developer.apple.com/documentation/foundation/dataprotocol/copybytes(to:)-3mk27
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# copyBytes(to:)

*Instance Method*

Copies the bytes of data from the type into a raw memory buffer.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
@discardableResult func copyBytes(to ptr: UnsafeMutableRawBufferPointer) -> Int
```

## Parameters

- `ptr`: A pointer to the raw memory buffer you want to copy the bytes into.

## Return Value

The number of bytes copied.

## Discussion

The following example copies the bytes from the raw memory buffer into the provided raw memory buffer:

```swift
let source: [UInt8] = [0, 1, 2]
var dest: [UInt8] = [0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]
dest.withUnsafeMutableBytes { destBufferPtr in
    let count = source.copyBytes(to: destBufferPtr)
    // count == 3
}
// dest = [0x00, 0x01, 0x02, 0xFF, 0xFF, 0xFF]

```

## See Also

### Copying Underlying Bytes

- [`copyBytes(to:)`](copybytes(to_)-52wps~cdcfb7.md) — Copies the bytes of data from the type into a typed memory buffer.
- [`copyBytes(to:count:)`](copybytes(to_count_)-6krsm~0f0947.md) — Copies the provided number of bytes from the start of the type into  a typed memory buffer.
- [`copyBytes(to:count:)`](copybytes(to_count_)-29t5~fe8e36.md) — Copies the provided number of bytes from the start of the type into a raw memory buffer.
- [`copyBytes(to:from:)`](copybytes(to_from_)-1ol47~709b80.md) — Copies a range of the bytes from the type into a typed memory buffer.
- [`copyBytes(to:from:)`](copybytes(to_from_)-1y839~92606f.md) — Copies a range of the bytes from the type into a raw memory buffer.
