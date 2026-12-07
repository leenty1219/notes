---
title: "withUnsafeMutableBytes(_:)"
path: /documentation/foundation/data/withunsafemutablebytes(_:)-7ac1g
url: https://developer.apple.com/documentation/foundation/data/withunsafemutablebytes(_:)-7ac1g
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+, Swift (deprecated 5.0)"
---

# withUnsafeMutableBytes(_:)

*Instance Method*

Mutates the raw bytes in the data’s buffer.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+, Swift (deprecated 5.0)

```swift
mutating func withUnsafeMutableBytes<ResultType, ContentType>(_ body: (UnsafeMutablePointer<ContentType>) throws -> ResultType) rethrows -> ResultType
```

## Discussion

This function assumes that you are mutating the contents.

> **Warning**
>
>  The byte pointer argument should not be stored and used outside of the lifetime of the call to the closure.

## See Also

### Accessing Underlying Memory

- [`withUnsafeBytes(_:)`](withunsafebytes(__)~c8e1c9.md) — Accesses the raw bytes in the data’s buffer.
- [`copyBytes(to:count:)`](copybytes(to_count_)~a580f3.md) — Copies the contents of the data to memory.
- [`copyBytes(to:from:)`](copybytes(to_from_)-8qk4r~b910c8.md) — Copies a subset of the contents of the data to memory.
- [`copyBytes(to:from:)`](copybytes(to_from_)-4o6zj~974363.md) — Copies the bytes in a range from the data into a buffer.
