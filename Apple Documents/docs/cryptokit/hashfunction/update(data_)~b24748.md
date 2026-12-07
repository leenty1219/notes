---
title: "update(data:)"
path: /documentation/cryptokit/hashfunction/update(data:)
url: https://developer.apple.com/documentation/cryptokit/hashfunction/update(data:)
kind: method
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# update(data:)

*Instance Method*

Incrementally updates the hash function with the given data.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
mutating func update<D>(data: D) where D : DataProtocol
```

## Parameters

- `data`: The next block of data for the ongoing digest calculation. You can provide this as any type that conforms to [`DataProtocol`](../../foundation/dataprotocol.md), like [`Data`](../../foundation/data.md) or an array of [`UInt8`](../../swift/uint8.md) instances.

## Discussion

Call this method one or more times to provide data to the hash function in blocks. After providing the last block of data, call the [`finalize()`](finalize().md) method to get the computed digest. Don’t call the update method again after finalizing the hash function.

## See Also

### Computing a hash iteratively

- [`init()`](init().md) — Creates a hash function.
- [`update(bufferPointer:)`](update(bufferpointer_)~d48f02.md) — Incrementally updates the hash function with the contents of the buffer.
- [`finalize()`](finalize().md) — Finalizes the hash function and returns the computed digest.
