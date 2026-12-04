---
title: "kCMBlockBufferStructureAllocationFailedErr"
path: /documentation/coremedia/kcmblockbufferstructureallocationfailederr
url: https://developer.apple.com/documentation/coremedia/kcmblockbufferstructureallocationfailederr
kind: var
module: Core Media
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# kCMBlockBufferStructureAllocationFailedErr

*Global Variable*

An error code that indicates the structure allocator failed to allocate a block buffer.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var kCMBlockBufferStructureAllocationFailedErr: OSStatus { get }
```

## See Also

### Errors

- [`kCMBlockBufferBadCustomBlockSourceErr`](kcmblockbufferbadcustomblocksourceerr.md) — An error code that indicates the custom block source is invalid.
- [`kCMBlockBufferBadLengthParameterErr`](kcmblockbufferbadlengthparametererr.md) — An error code that indicates the block length is zero or doesn’t equal the size of the memory block.
- [`kCMBlockBufferBadOffsetParameterErr`](kcmblockbufferbadoffsetparametererr.md) — An error code that indicates the offset doesn’t point to the location of data in the memory block.
- [`kCMBlockBufferBadPointerParameterErr`](kcmblockbufferbadpointerparametererr.md) — An error code that indicates the block buffer reference is invalid.
- [`kCMBlockBufferBlockAllocationFailedErr`](kcmblockbufferblockallocationfailederr.md) — An error code that indicates the block allocator failed to allocate a memory block.
- [`kCMBlockBufferEmptyBBufErr`](kcmblockbufferemptybbuferr.md) — An error code that indicates the block buffer is empty.
- [`kCMBlockBufferInsufficientSpaceErr`](kcmblockbufferinsufficientspaceerr.md) — An error code that indicates the system failed to create a new buffer because of insufficient space at the buffer out location.
- [`kCMBlockBufferUnallocatedBlockErr`](kcmblockbufferunallocatedblockerr.md) — An error code that indicates the system encountered an unallocated memory block.
- [`kCMBlockBufferNoErr`](kcmblockbuffernoerr.md) — A code that indicates the system successfully created a block buffer with no errors.
