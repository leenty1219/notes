---
title: "append(buffer:allocator:flags:)"
path: /documentation/coremedia/cmblockbuffer/append(buffer:allocator:flags:)-8fws8
url: https://developer.apple.com/documentation/coremedia/cmblockbuffer/append(buffer:allocator:flags:)-8fws8
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# append(buffer:allocator:flags:)

*Instance Method*

Adds a sliced memory block to a block buffer using a custom allocator.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func append(buffer: Slice<UnsafeMutableRawBufferPointer>, allocator: CFAllocator? = kCFAllocatorDefault, flags: CMBlockBuffer.Flags = []) throws
```

## Parameters

- `buffer`: A block of memory to hold buffered data.
- `allocator`: An allocator for the memory block.
- `flags`: Feature and control flags.

## See Also

### Modifying a Block Buffer

- [`append(length:allocator:range:flags:)`](append(length_allocator_range_flags_)~6e07f3.md) — Adds a memory block to an existing block buffer.
- [`append(buffer:allocator:flags:)`](append(buffer_allocator_flags_)-28keu~82d83f.md) — Adds a memory block to a block buffer using a custom allocator.
- [`append(length:allocator:deallocator:range:flags:)`](append(length_allocator_deallocator_range_flags_)~e6f1a2.md) — Adds a memory block to a block buffer using a custom allocator and deallocator.
- [`append(buffer:deallocator:flags:)`](append(buffer_deallocator_flags_)-3bfef~e0471a.md) — Adds a memory block to a block buffer with a custom deallocator.
- [`append(buffer:deallocator:flags:)`](append(buffer_deallocator_flags_)-1ibzz~d0f43e.md) — Adds a sliced memory block to a block buffer with a custom deallocator.
- [`CMBlockBuffer.CustomBlockAllocator`](customblockallocator.md) — A type that allocates memory blocks.
- [`CMBlockBuffer.CustomBlockDeallocator`](customblockdeallocator.md) — A type that deallocates memory blocks.
- [`append(bufferReference:flags:)`](append(bufferreference_flags_)~cd896f.md) — Adds a reference to another block buffer.
- [`assureBlockMemory()`](assureblockmemory().md) — Assures that the system allocates all memory blocks.
- [`withUnsafeMutableBytes(atOffset:_:)`](withunsafemutablebytes(atoffset___)~ad7ae4.md) — Accesses the data that a block buffer represents.
