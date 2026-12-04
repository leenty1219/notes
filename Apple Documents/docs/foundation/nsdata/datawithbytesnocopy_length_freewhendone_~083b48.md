---
title: "dataWithBytesNoCopy:length:freeWhenDone:"
path: /documentation/foundation/nsdata/datawithbytesnocopy:length:freewhendone:
url: https://developer.apple.com/documentation/foundation/nsdata/datawithbytesnocopy:length:freewhendone:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# dataWithBytesNoCopy:length:freeWhenDone:

*Type Method*

Creates a data object that holds a given number of bytes from a given buffer.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) dataWithBytesNoCopy:(void *) bytes length:(NSUInteger) length freeWhenDone:(BOOL) b;
```

## Parameters

- `bytes`: A buffer containing data for the new object. If `freeWhenDone` is [`true`](../../swift/true.md), `bytes` must point to a memory block allocated with `malloc`.
- `length`: The number of bytes to hold from `bytes`. This value must not exceed the length of `bytes`.
- `b`: If [`true`](../../swift/true.md), the returned object takes ownership of the `bytes` pointer and frees it on deallocation.

## See Also

### Creating Data

- [`data`](data.md) — Creates an empty data object.
- [`dataWithBytes:length:`](datawithbytes_length_~48a3f1.md) — Creates a data object containing a given number of bytes copied from a given buffer.
- [`dataWithBytesNoCopy:length:`](datawithbytesnocopy_length_~480538.md) — Creates a data object that holds a given number of bytes from a given buffer.
- [`dataWithData:`](datawithdata_~87d686.md) — Creates a data object containing the contents of another data object.
- [`init(bytes:length:)`](init(bytes_length_)~dc9026.md) — Initializes a data object filled with a given number of bytes copied from a given buffer.
- [`init(bytesNoCopy:length:)`](init(bytesnocopy_length_)~bcd3a9.md) — Initializes a data object filled with a given number of bytes of data from a given buffer.
- [`init(bytesNoCopy:length:deallocator:)`](init(bytesnocopy_length_deallocator_)~c2e8cd.md) — Initializes a data object filled with a given number of bytes of data from a given buffer, with a custom deallocator block.
- [`init(bytesNoCopy:length:freeWhenDone:)`](init(bytesnocopy_length_freewhendone_)~4a65e5.md) — Initializes a newly allocated data object by adding the given number of bytes from the given buffer.
- [`init(data:)`](init(data_)~bd64cf.md) — Initializes a data object with the contents of another data object.
