---
title: "init(bytes:)"
path: /documentation/dispatch/dispatchdata/init(bytes:)-mkbp
url: https://developer.apple.com/documentation/dispatch/dispatchdata/init(bytes:)-mkbp
kind: init
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS, Swift (deprecated 4.0)"
---

# init(bytes:)

*Initializer*

Initialize a data object with copied memory content.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS, Swift (deprecated 4.0)

```swift
init(bytes buffer: UnsafeBufferPointer<UInt8>)
```

## Parameters

- `buffer`: A pointer to the memory. It will be copied.

## See Also

### Deprecated

- [`init(bytesNoCopy:deallocator:)`](init(bytesnocopy_deallocator_)-7h08w~7a6813.md) — Initialize a data object without copying the bytes.
- [`append(_:count:)`](append(__count_)~62f06c.md)
- [`copyBytes(to:count:)`](copybytes(to_count_)-4ffyj~e64e6c.md)
- [`copyBytes(to:from:)`](copybytes(to_from_)-6ztcb~86acdd.md)
