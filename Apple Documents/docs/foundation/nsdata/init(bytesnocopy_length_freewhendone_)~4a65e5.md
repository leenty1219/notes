---
title: "init(bytesNoCopy:length:freeWhenDone:)"
path: /documentation/foundation/nsdata/init(bytesnocopy:length:freewhendone:)
url: https://developer.apple.com/documentation/foundation/nsdata/init(bytesnocopy:length:freewhendone:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(bytesNoCopy:length:freeWhenDone:)

*Initializer*

Initializes a newly allocated data object by adding the given number of bytes from the given buffer.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(bytesNoCopy bytes: UnsafeMutableRawPointer, length: Int, freeWhenDone b: Bool)
```

## Parameters

- `bytes`: A buffer containing data for the new object. If `flag` is [`true`](../../swift/true.md), `bytes` must point to a memory block allocated with `malloc`.
- `length`: The number of bytes to hold from `bytes`. This value must not exceed the length of `bytes`.
- `b`: If [`true`](../../swift/true.md), the returned object takes ownership of the `bytes` pointer and frees it on deallocation.

## See Also

### Creating Data

- [`init(bytes:length:)`](init(bytes_length_)~dc9026.md) — Initializes a data object filled with a given number of bytes copied from a given buffer.
- [`init(bytesNoCopy:length:)`](init(bytesnocopy_length_)~bcd3a9.md) — Initializes a data object filled with a given number of bytes of data from a given buffer.
- [`init(bytesNoCopy:length:deallocator:)`](init(bytesnocopy_length_deallocator_)~c2e8cd.md) — Initializes a data object filled with a given number of bytes of data from a given buffer, with a custom deallocator block.
- [`init(data:)`](init(data_)~bd64cf.md) — Initializes a data object with the contents of another data object.
