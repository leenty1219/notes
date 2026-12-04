---
title: "data"
path: /documentation/foundation/nsdata/data
url: https://developer.apple.com/documentation/foundation/nsdata/data
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# data

*Type Method*

Creates an empty data object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) data;
```

## Discussion

This method is declared primarily for the use of mutable subclasses of [NSData](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/PropertyLists/OldStylePlists/OldStylePLists.html#//apple_ref/doc/uid/20001012-47169).

## See Also

### Related Documentation

- [Binary Data Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/BinaryData/BinaryData.html#//apple_ref/doc/uid/10000037i)
- [Property List Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/PropertyLists/Introduction/Introduction.html#//apple_ref/doc/uid/10000048i)

### Creating Data

- [`dataWithBytes:length:`](datawithbytes_length_~48a3f1.md) — Creates a data object containing a given number of bytes copied from a given buffer.
- [`dataWithBytesNoCopy:length:`](datawithbytesnocopy_length_~480538.md) — Creates a data object that holds a given number of bytes from a given buffer.
- [`dataWithBytesNoCopy:length:freeWhenDone:`](datawithbytesnocopy_length_freewhendone_~083b48.md) — Creates a data object that holds a given number of bytes from a given buffer.
- [`dataWithData:`](datawithdata_~87d686.md) — Creates a data object containing the contents of another data object.
- [`init(bytes:length:)`](init(bytes_length_)~dc9026.md) — Initializes a data object filled with a given number of bytes copied from a given buffer.
- [`init(bytesNoCopy:length:)`](init(bytesnocopy_length_)~bcd3a9.md) — Initializes a data object filled with a given number of bytes of data from a given buffer.
- [`init(bytesNoCopy:length:deallocator:)`](init(bytesnocopy_length_deallocator_)~c2e8cd.md) — Initializes a data object filled with a given number of bytes of data from a given buffer, with a custom deallocator block.
- [`init(bytesNoCopy:length:freeWhenDone:)`](init(bytesnocopy_length_freewhendone_)~4a65e5.md) — Initializes a newly allocated data object by adding the given number of bytes from the given buffer.
- [`init(data:)`](init(data_)~bd64cf.md) — Initializes a data object with the contents of another data object.
