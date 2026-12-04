---
title: "finalize()"
path: /documentation/cryptokit/hashfunction/finalize()
url: https://developer.apple.com/documentation/cryptokit/hashfunction/finalize()
kind: method
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# finalize()

*Instance Method*

Finalizes the hash function and returns the computed digest.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func finalize() -> Self.Digest
```

## Return Value

The computed digest of the data.

## Discussion

Call this method after you provide the hash function with all the data to hash using one or more calls to the [`update(data:)`](update(data_)~b24748.md) or [`update(bufferPointer:)`](update(bufferpointer_)~d48f02.md) method. After finalizing the hash function, discard it. To compute a new digest, create a new hash function with a call to the [`init()`](init().md) method.

## See Also

### Computing a hash iteratively

- [`init()`](init().md) — Creates a hash function.
- [`update(data:)`](update(data_)~b24748.md) — Incrementally updates the hash function with the given data.
- [`update(bufferPointer:)`](update(bufferpointer_)~d48f02.md) — Incrementally updates the hash function with the contents of the buffer.
