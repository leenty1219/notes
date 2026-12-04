---
title: "copyBytes(to:count:)"
path: /documentation/foundation/dataprotocol/copybytes(to:count:)-6krsm
url: https://developer.apple.com/documentation/foundation/dataprotocol/copybytes(to:count:)-6krsm
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# copyBytes(to:count:)

*Instance Method*

Copies the provided number of bytes from the start of the type into  a typed memory buffer.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
@discardableResult func copyBytes<DestinationType>(to: UnsafeMutableBufferPointer<DestinationType>, count: Int) -> Int
```

## Parameters

- `to`: A typed pointer to the buffer you want to copy the bytes into.
- `count`: The number of bytes to copy.

## Return Value

The number of bytes copied.

## Discussion

The following example copies the number of bytes that `count` identified from the beginning of the raw memory buffer into the provided typed memory buffer:

```swift
let source: [UInt8] = [0, 1, 2]
var dest: [UInt8] = [0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]
dest.withUnsafeMutableBufferPointer { typedMemBuffer in
    let count = source.copyBytes(to: typedMemBuffer, count: 1)
    // count == 1
}
// dest = [0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]

```

## Default Implementations

### DataProtocol Implementations

- [`copyBytes(to:count:)`](copybytes(to_count_)-45x1l~c0101f.md) — Copies the provided number of bytes from the start of the type into a raw memory buffer.
- [`copyBytes(to:count:)`](copybytes(to_count_)-9wm8s~ea1748.md) — Copies the provided number of bytes from the start of the type into a typed memory buffer.

## See Also

### Copying Underlying Bytes

- [`copyBytes(to:)`](copybytes(to_)-52wps~cdcfb7.md) — Copies the bytes of data from the type into a typed memory buffer.
- [`copyBytes(to:)`](copybytes(to_)-3mk27~6fe9d1.md) — Copies the bytes of data from the type into a raw memory buffer.
- [`copyBytes(to:count:)`](copybytes(to_count_)-29t5~fe8e36.md) — Copies the provided number of bytes from the start of the type into a raw memory buffer.
- [`copyBytes(to:from:)`](copybytes(to_from_)-1ol47~709b80.md) — Copies a range of the bytes from the type into a typed memory buffer.
- [`copyBytes(to:from:)`](copybytes(to_from_)-1y839~92606f.md) — Copies a range of the bytes from the type into a raw memory buffer.
