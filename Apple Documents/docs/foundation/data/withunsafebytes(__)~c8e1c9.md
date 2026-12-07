---
title: "withUnsafeBytes(_:)"
path: /documentation/foundation/data/withunsafebytes(_:)
url: https://developer.apple.com/documentation/foundation/data/withunsafebytes(_:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+, Swift (deprecated 5.0)"
---

# withUnsafeBytes(_:)

*Instance Method*

Accesses the raw bytes in the data’s buffer.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+, Swift (deprecated 5.0)

```swift
func withUnsafeBytes<ResultType, ContentType>(_ body: (UnsafePointer<ContentType>) throws -> ResultType) rethrows -> ResultType
```

## Discussion

> **Warning**
>
>  The byte pointer argument should not be stored and used outside of the lifetime of the call to the closure.

## See Also

### Accessing Underlying Memory

- [`withUnsafeMutableBytes(_:)`](withunsafemutablebytes(__)-7ac1g~8af862.md) — Mutates the raw bytes in the data’s buffer.
- [`copyBytes(to:count:)`](copybytes(to_count_)~a580f3.md) — Copies the contents of the data to memory.
- [`copyBytes(to:from:)`](copybytes(to_from_)-8qk4r~b910c8.md) — Copies a subset of the contents of the data to memory.
- [`copyBytes(to:from:)`](copybytes(to_from_)-4o6zj~974363.md) — Copies the bytes in a range from the data into a buffer.
