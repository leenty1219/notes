---
title: "Memory Management Functions"
path: /documentation/foundation/memory-management-functions
url: https://developer.apple.com/documentation/foundation/memory-management-functions
kind: collectionGroup
module: Foundation
---

# Memory Management Functions

*API Collection*

Perform low-level memory management tasks.

## Topics

### Core Foundation ARC Integration

- [`CFBridgingRetain(_:)`](cfbridgingretain(__)~4219eb.md) — Casts an Objective-C pointer to a Core Foundation pointer and also transfers ownership to the caller.

### Memory Management

- [`NSAllocateMemoryPages(_:)`](nsallocatememorypages(__)~a5953d.md) — Allocates a new block of memory.
- [`NSCopyMemoryPages(_:_:_:)`](nscopymemorypages(______)~6914d1.md) — Copies a block of memory.
- [`NSDeallocateMemoryPages(_:_:)`](nsdeallocatememorypages(____)~61273f.md) — Deallocates the specified block of memory.
- [`NSLogPageSize()`](nslogpagesize().md) — Returns the binary log of the page size.
- [`NSPageSize()`](nspagesize().md) — Returns the number of bytes in a page.
- [`NSRealMemoryAvailable()`](nsrealmemoryavailable().md) — Returns information about the user’s system. *(deprecated)*
- [`NSRoundDownToMultipleOfPageSize(_:)`](nsrounddowntomultipleofpagesize(__)~a218d3.md) — Returns the specified number of bytes rounded down to a multiple of the page size.
- [`NSRoundUpToMultipleOfPageSize(_:)`](nsrounduptomultipleofpagesize(__)~85c7fe.md) — Returns the specified number of bytes rounded up to a multiple of the page size.

## See Also

### Memory Management


