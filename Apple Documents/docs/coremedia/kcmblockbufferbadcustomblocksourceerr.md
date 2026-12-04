---
title: "kCMBlockBufferBadCustomBlockSourceErr"
path: /documentation/coremedia/kcmblockbufferbadcustomblocksourceerr
url: https://developer.apple.com/documentation/coremedia/kcmblockbufferbadcustomblocksourceerr
kind: var
module: Core Media
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# kCMBlockBufferBadCustomBlockSourceErr

*Global Variable*

An error code that indicates the custom block source is invalid.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var kCMBlockBufferBadCustomBlockSourceErr: OSStatus { get }
```

## See Also

### Errors

- [`kCMBlockBufferBadLengthParameterErr`](kcmblockbufferbadlengthparametererr.md) — An error code that indicates the block length is zero or doesn’t equal the size of the memory block.
- [`kCMBlockBufferBadOffsetParameterErr`](kcmblockbufferbadoffsetparametererr.md) — An error code that indicates the offset doesn’t point to the location of data in the memory block.
- [`kCMBlockBufferBadPointerParameterErr`](kcmblockbufferbadpointerparametererr.md) — An error code that indicates the block buffer reference is invalid.
- [`kCMBlockBufferBlockAllocationFailedErr`](kcmblockbufferblockallocationfailederr.md) — An error code that indicates the block allocator failed to allocate a memory block.
- [`kCMBlockBufferEmptyBBufErr`](kcmblockbufferemptybbuferr.md) — An error code that indicates the block buffer is empty.
- [`kCMBlockBufferInsufficientSpaceErr`](kcmblockbufferinsufficientspaceerr.md) — An error code that indicates the system failed to create a new buffer because of insufficient space at the buffer out location.
- [`kCMBlockBufferStructureAllocationFailedErr`](kcmblockbufferstructureallocationfailederr.md) — An error code that indicates the structure allocator failed to allocate a block buffer.
- [`kCMBlockBufferUnallocatedBlockErr`](kcmblockbufferunallocatedblockerr.md) — An error code that indicates the system encountered an unallocated memory block.
- [`kCMBlockBufferNoErr`](kcmblockbuffernoerr.md) — A code that indicates the system successfully created a block buffer with no errors.
