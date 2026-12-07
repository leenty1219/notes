---
title: "ContiguousBytes"
path: /documentation/foundation/contiguousbytes
url: https://developer.apple.com/documentation/foundation/contiguousbytes
kind: protocol
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# ContiguousBytes

*Protocol*

A protocol that declares the type offers direct access to the underlying raw bytes in a contiguous manner.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
protocol ContiguousBytes : ~Copyable, ~Escapable
```

## Topics

### Accessing Underlying Storage

- [`withUnsafeBytes(_:)`](contiguousbytes/withunsafebytes(__)~c8e1c9.md) — Calls the given closure with a pointer to the underlying bytes of the type’s contiguous storage.

### Instance Methods

- [`withBytes(_:)`](contiguousbytes/withbytes(__)~0e3a94.md) — Calls the given closure with the contents of underlying storage.

## Relationships

### Conforming Types

- [`Data`](data.md) — A byte buffer in memory.

## See Also

### Binary Data

- [`Data`](data.md) — A byte buffer in memory.
- [`DataProtocol`](dataprotocol.md) — A protocol that provides consistent data access to the bytes underlying contiguous and noncontiguous data buffers.
- [`MutableDataProtocol`](mutabledataprotocol.md) — A protocol that provides consistent data access to the bytes underlying contiguous and noncontiguous mutable data buffers.
