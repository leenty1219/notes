---
title: "finalize()"
path: /documentation/cryptokit/sha3_512/finalize()
url: https://developer.apple.com/documentation/cryptokit/sha3_512/finalize()
kind: method
module: Apple CryptoKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# finalize()

*Instance Method*

Finalizes the hash function and returns the computed digest.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func finalize() -> SHA3_512.Digest
```

## Return Value

The computed digest of the data.

## Discussion

Call this method after you provide the hash function with all the data to hash by making one or more calls to the `update(data:)` or [`update(bufferPointer:)`](update(bufferpointer_)~d48f02.md) method. After finalizing the hash function, discard it. To compute a new digest, create a new hash function with a call to the [`init()`](init().md) method.
