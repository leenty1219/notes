---
title: "copyBytes(to:from:)"
path: /documentation/foundation/data/copybytes(to:from:)-8qk4r
url: https://developer.apple.com/documentation/foundation/data/copybytes(to:from:)-8qk4r
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# copyBytes(to:from:)

*Instance Method*

Copies a subset of the contents of the data to memory.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func copyBytes(to pointer: UnsafeMutablePointer<UInt8>, from range: Range<Data.Index>)
```

## Parameters

- `pointer`: A pointer to the buffer you wish to copy the bytes into.
- `range`: The range in the `Data` to copy.

## Discussion

> **Warning**
>
>  This method does not verify that the contents at pointer have enough space to hold the required number of bytes.

## See Also

### Accessing Underlying Memory

- [`withUnsafeBytes(_:)`](withunsafebytes(__)~c8e1c9.md) — Accesses the raw bytes in the data’s buffer.
- [`withUnsafeMutableBytes(_:)`](withunsafemutablebytes(__)-7ac1g~8af862.md) — Mutates the raw bytes in the data’s buffer.
- [`copyBytes(to:count:)`](copybytes(to_count_)~a580f3.md) — Copies the contents of the data to memory.
- [`copyBytes(to:from:)`](copybytes(to_from_)-4o6zj~974363.md) — Copies the bytes in a range from the data into a buffer.
