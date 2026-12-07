---
title: "init(bytes:length:)"
path: /documentation/foundation/nsdata/init(bytes:length:)
url: https://developer.apple.com/documentation/foundation/nsdata/init(bytes:length:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(bytes:length:)

*Initializer*

Initializes a data object filled with a given number of bytes copied from a given buffer.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(bytes: UnsafeRawPointer?, length: Int)
```

## Discussion

A data object initialized by adding to it `length` bytes of data copied from the buffer `bytes`. The returned object might be different than the original receiver.

## See Also

### Creating Data

- [`init(bytesNoCopy:length:)`](init(bytesnocopy_length_)~bcd3a9.md) — Initializes a data object filled with a given number of bytes of data from a given buffer.
- [`init(bytesNoCopy:length:deallocator:)`](init(bytesnocopy_length_deallocator_)~c2e8cd.md) — Initializes a data object filled with a given number of bytes of data from a given buffer, with a custom deallocator block.
- [`init(bytesNoCopy:length:freeWhenDone:)`](init(bytesnocopy_length_freewhendone_)~4a65e5.md) — Initializes a newly allocated data object by adding the given number of bytes from the given buffer.
- [`init(data:)`](init(data_)~bd64cf.md) — Initializes a data object with the contents of another data object.
