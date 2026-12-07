---
title: "append(length:allocator:range:flags:)"
path: /documentation/coremedia/cmblockbuffer/append(length:allocator:range:flags:)
url: https://developer.apple.com/documentation/coremedia/cmblockbuffer/append(length:allocator:range:flags:)
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# append(length:allocator:range:flags:)

*Instance Method*

Adds a memory block to an existing block buffer.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func append(length: Int, allocator: CFAllocator? = kCFAllocatorDefault, range: Range<Int>? = nil, flags: CMBlockBuffer.Flags = []) throws
```

## Parameters

- `length`: The length of the memory block in bytes. Must not be zero. This is the size to allocate when you call the [`assureBlockMemory()`](assureblockmemory().md) function.
- `allocator`: The allocator to use to allocate the memory block.
- `range`: The range within the memory block to which the block buffer should refer to data. If this value is `nil`, the block buffer uses the whole memory block.
- `flags`: Flags to control the behavior of the operation.

## See Also

### Modifying a Block Buffer

- [`append(buffer:allocator:flags:)`](append(buffer_allocator_flags_)-28keu~82d83f.md) — Adds a memory block to a block buffer using a custom allocator.
- [`append(buffer:allocator:flags:)`](append(buffer_allocator_flags_)-8fws8~07cc89.md) — Adds a sliced memory block to a block buffer using a custom allocator.
- [`append(length:allocator:deallocator:range:flags:)`](append(length_allocator_deallocator_range_flags_)~e6f1a2.md) — Adds a memory block to a block buffer using a custom allocator and deallocator.
- [`append(buffer:deallocator:flags:)`](append(buffer_deallocator_flags_)-3bfef~e0471a.md) — Adds a memory block to a block buffer with a custom deallocator.
- [`append(buffer:deallocator:flags:)`](append(buffer_deallocator_flags_)-1ibzz~d0f43e.md) — Adds a sliced memory block to a block buffer with a custom deallocator.
- [`CMBlockBuffer.CustomBlockAllocator`](customblockallocator.md) — A type that allocates memory blocks.
- [`CMBlockBuffer.CustomBlockDeallocator`](customblockdeallocator.md) — A type that deallocates memory blocks.
- [`append(bufferReference:flags:)`](append(bufferreference_flags_)~cd896f.md) — Adds a reference to another block buffer.
- [`assureBlockMemory()`](assureblockmemory().md) — Assures that the system allocates all memory blocks.
- [`withUnsafeMutableBytes(atOffset:_:)`](withunsafemutablebytes(atoffset___)~ad7ae4.md) — Accesses the data that a block buffer represents.
