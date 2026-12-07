---
title: "copyBytes(to:from:)"
path: /documentation/foundation/dataprotocol/copybytes(to:from:)-1ol47
url: https://developer.apple.com/documentation/foundation/dataprotocol/copybytes(to:from:)-1ol47
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# copyBytes(to:from:)

*Instance Method*

Copies a range of the bytes from the type into a typed memory buffer.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
@discardableResult func copyBytes<DestinationType, R>(to: UnsafeMutableBufferPointer<DestinationType>, from: R) -> Int where R : RangeExpression, Self.Index == R.Bound
```

## Parameters

- `to`: A typed pointer to the buffer you want to copy the bytes into.
- `from`: The range of bytes to copy.

## Return Value

The number of bytes copied.

## Discussion

The following example copies the source bytes that the provided range identifies into the beginning of the specified typed memory buffer:

```swift
let source: [UInt8] = [0, 1, 2]
var dest: [UInt8] = [0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]
dest.withUnsafeMutableBufferPointer { typedMemBuffer in
    source.copyBytes(to: typedMemBuffer, from: 1...2)
}
// dest = [0x01, 0x02, 0xFF, 0xFF, 0xFF, 0xFF]

```

## Default Implementations

### DataProtocol Implementations

- [`copyBytes(to:from:)`](copybytes(to_from_)-2u470~c31610.md) — Copies a range of the bytes from the type into a raw memory buffer.
- [`copyBytes(to:from:)`](copybytes(to_from_)-44inx~b5e70e.md) — Copies a range of the bytes from the type into a typed memory buffer.
- [`copyBytes(to:from:)`](copybytes(to_from_)-9bgoo~d0c6f8.md) — Copies a range of the bytes from the type into a typed memory buffer.

## See Also

### Copying Underlying Bytes

- [`copyBytes(to:)`](copybytes(to_)-52wps~cdcfb7.md) — Copies the bytes of data from the type into a typed memory buffer.
- [`copyBytes(to:)`](copybytes(to_)-3mk27~6fe9d1.md) — Copies the bytes of data from the type into a raw memory buffer.
- [`copyBytes(to:count:)`](copybytes(to_count_)-6krsm~0f0947.md) — Copies the provided number of bytes from the start of the type into  a typed memory buffer.
- [`copyBytes(to:count:)`](copybytes(to_count_)-29t5~fe8e36.md) — Copies the provided number of bytes from the start of the type into a raw memory buffer.
- [`copyBytes(to:from:)`](copybytes(to_from_)-1y839~92606f.md) — Copies a range of the bytes from the type into a raw memory buffer.
