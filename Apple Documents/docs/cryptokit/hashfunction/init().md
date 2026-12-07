---
title: "init()"
path: /documentation/cryptokit/hashfunction/init()
url: https://developer.apple.com/documentation/cryptokit/hashfunction/init()
kind: init
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init()

*Initializer*

Creates a hash function.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init()
```

## Discussion

Initialize a new hash function by calling this method if you want to hash the data iteratively, such as when you don’t have a buffer large enough to hold all the data at once. Provide data blocks to the hash function using the [`update(data:)`](update(data_)~b24748.md) or [`update(bufferPointer:)`](update(bufferpointer_)~d48f02.md) method. After providing all the data, call [`finalize()`](finalize().md) to get the digest.

If your data fits into a single buffer, you can use the [`hash(data:)`](hash(data_)~22950b.md) method instead to compute the digest in a single call.

## See Also

### Computing a hash iteratively

- [`update(data:)`](update(data_)~b24748.md) — Incrementally updates the hash function with the given data.
- [`update(bufferPointer:)`](update(bufferpointer_)~d48f02.md) — Incrementally updates the hash function with the contents of the buffer.
- [`finalize()`](finalize().md) — Finalizes the hash function and returns the computed digest.
