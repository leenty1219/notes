---
title: "init(bytesNoCopy:deallocator:)"
path: /documentation/dispatch/dispatchdata/init(bytesnocopy:deallocator:)-7h08w
url: https://developer.apple.com/documentation/dispatch/dispatchdata/init(bytesnocopy:deallocator:)-7h08w
kind: init
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS, Swift (deprecated 4.0)"
---

# init(bytesNoCopy:deallocator:)

*Initializer*

Initialize a data object without copying the bytes.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS, Swift (deprecated 4.0)

```swift
init(bytesNoCopy bytes: UnsafeBufferPointer<UInt8>, deallocator: DispatchData.Deallocator = .free)
```

## Parameters

- `bytes`: A pointer to the bytes.
- `deallocator`: Specifies the mechanism to free the indicated buffer.

## See Also

### Deprecated

- [`init(bytes:)`](init(bytes_)-mkbp~eec622.md) — Initialize a data object with copied memory content.
- [`append(_:count:)`](append(__count_)~62f06c.md)
- [`copyBytes(to:count:)`](copybytes(to_count_)-4ffyj~e64e6c.md)
- [`copyBytes(to:from:)`](copybytes(to_from_)-6ztcb~86acdd.md)
