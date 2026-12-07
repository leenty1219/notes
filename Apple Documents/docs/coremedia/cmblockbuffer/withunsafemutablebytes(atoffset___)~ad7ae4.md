---
title: "withUnsafeMutableBytes(atOffset:_:)"
path: /documentation/coremedia/cmblockbuffer/withunsafemutablebytes(atoffset:_:)
url: https://developer.apple.com/documentation/coremedia/cmblockbuffer/withunsafemutablebytes(atoffset:_:)
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# withUnsafeMutableBytes(atOffset:_:)

*Instance Method*

Accesses the data that a block buffer represents.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func withUnsafeMutableBytes<R>(atOffset offset: Int = 0, _ body: (UnsafeMutableRawBufferPointer) throws -> R) throws -> R
```

## Parameters

- `offset`: An offset within the buffer’s offset range.
- `body`: A closure the system calls with an [`UnsafeMutableRawBufferPointer`](../../swift/unsafemutablerawbufferpointer.md) parameter that points to contiguous storage in the block buffer.

## Return Value

The value, if any, that the body parameter returns

## See Also

### Modifying a Block Buffer

- [`append(length:allocator:range:flags:)`](append(length_allocator_range_flags_)~6e07f3.md) — Adds a memory block to an existing block buffer.
- [`append(buffer:allocator:flags:)`](append(buffer_allocator_flags_)-28keu~82d83f.md) — Adds a memory block to a block buffer using a custom allocator.
- [`append(buffer:allocator:flags:)`](append(buffer_allocator_flags_)-8fws8~07cc89.md) — Adds a sliced memory block to a block buffer using a custom allocator.
- [`append(length:allocator:deallocator:range:flags:)`](append(length_allocator_deallocator_range_flags_)~e6f1a2.md) — Adds a memory block to a block buffer using a custom allocator and deallocator.
- [`append(buffer:deallocator:flags:)`](append(buffer_deallocator_flags_)-3bfef~e0471a.md) — Adds a memory block to a block buffer with a custom deallocator.
- [`append(buffer:deallocator:flags:)`](append(buffer_deallocator_flags_)-1ibzz~d0f43e.md) — Adds a sliced memory block to a block buffer with a custom deallocator.
- [`CMBlockBuffer.CustomBlockAllocator`](customblockallocator.md) — A type that allocates memory blocks.
- [`CMBlockBuffer.CustomBlockDeallocator`](customblockdeallocator.md) — A type that deallocates memory blocks.
- [`append(bufferReference:flags:)`](append(bufferreference_flags_)~cd896f.md) — Adds a reference to another block buffer.
- [`assureBlockMemory()`](assureblockmemory().md) — Assures that the system allocates all memory blocks.
