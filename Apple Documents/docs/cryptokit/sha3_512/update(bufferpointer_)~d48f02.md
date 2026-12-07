---
title: "update(bufferPointer:)"
path: /documentation/cryptokit/sha3_512/update(bufferpointer:)
url: https://developer.apple.com/documentation/cryptokit/sha3_512/update(bufferpointer:)
kind: method
module: Apple CryptoKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# update(bufferPointer:)

*Instance Method*

Incrementally updates the hash function with the contents of the buffer.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
mutating func update(bufferPointer: UnsafeRawBufferPointer)
```

## Parameters

- `bufferPointer`: A pointer to the next block of data for the ongoing digest calculation.

## Discussion

Call this method one or more times to provide data to the hash function in blocks. After providing the last block of data, call the [`finalize()`](finalize().md) method to get the computed digest. Don’t call the update method again after finalizing the hash function.

> **Note**
>
> Typically, it’s safer to use an instance of [`Data`](../../foundation/data.md), or some other type that conforms to the [`DataProtocol`](../../foundation/dataprotocol.md), to hold your data. When possible, use the `update(data:)` method instead.
