---
title: "update(bufferPointer:)"
path: /documentation/cryptokit/hashfunction/update(bufferpointer:)
url: https://developer.apple.com/documentation/cryptokit/hashfunction/update(bufferpointer:)
kind: method
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# update(bufferPointer:)

*Instance Method*

Incrementally updates the hash function with the contents of the buffer.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
mutating func update(bufferPointer: UnsafeRawBufferPointer)
```

## Parameters

- `bufferPointer`: A pointer to the next block of data for the ongoing digest calculation.

## Discussion

Call this method one or more times to provide data to the hash function in blocks. After providing the last block of data, call the [`finalize()`](finalize().md) method to get the computed digest. Don’t call the update method again after finalizing the hash function.

> **Note**
>
> Typically, it’s safer to use an instance of [`Data`](../../foundation/data.md), or some other type that conforms to the [`DataProtocol`](../../foundation/dataprotocol.md), to hold your data. When possible, use the [`update(data:)`](update(data_)~b24748.md) method instead.

## See Also

### Computing a hash iteratively

- [`init()`](init().md) — Creates a hash function.
- [`update(data:)`](update(data_)~b24748.md) — Incrementally updates the hash function with the given data.
- [`finalize()`](finalize().md) — Finalizes the hash function and returns the computed digest.
