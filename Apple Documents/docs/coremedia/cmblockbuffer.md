---
title: "CMBlockBuffer"
path: /documentation/coremedia/cmblockbuffer
url: https://developer.apple.com/documentation/coremedia/cmblockbuffer
kind: class
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMBlockBuffer

*Class*

A reference to a block buffer instance.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
class CMBlockBuffer
```

## Topics

### Modifying a Block Buffer

- [`append(length:allocator:range:flags:)`](cmblockbuffer/append(length_allocator_range_flags_)~6e07f3.md) — Adds a memory block to an existing block buffer.
- [`append(buffer:allocator:flags:)`](cmblockbuffer/append(buffer_allocator_flags_)-28keu~82d83f.md) — Adds a memory block to a block buffer using a custom allocator.
- [`append(buffer:allocator:flags:)`](cmblockbuffer/append(buffer_allocator_flags_)-8fws8~07cc89.md) — Adds a sliced memory block to a block buffer using a custom allocator.
- [`append(length:allocator:deallocator:range:flags:)`](cmblockbuffer/append(length_allocator_deallocator_range_flags_)~e6f1a2.md) — Adds a memory block to a block buffer using a custom allocator and deallocator.
- [`append(buffer:deallocator:flags:)`](cmblockbuffer/append(buffer_deallocator_flags_)-3bfef~e0471a.md) — Adds a memory block to a block buffer with a custom deallocator.
- [`append(buffer:deallocator:flags:)`](cmblockbuffer/append(buffer_deallocator_flags_)-1ibzz~d0f43e.md) — Adds a sliced memory block to a block buffer with a custom deallocator.
- [`CMBlockBuffer.CustomBlockAllocator`](cmblockbuffer/customblockallocator.md) — A type that allocates memory blocks.
- [`CMBlockBuffer.CustomBlockDeallocator`](cmblockbuffer/customblockdeallocator.md) — A type that deallocates memory blocks.
- [`append(bufferReference:flags:)`](cmblockbuffer/append(bufferreference_flags_)~cd896f.md) — Adds a reference to another block buffer.
- [`assureBlockMemory()`](cmblockbuffer/assureblockmemory().md) — Assures that the system allocates all memory blocks.
- [`withUnsafeMutableBytes(atOffset:_:)`](cmblockbuffer/withunsafemutablebytes(atoffset___)~ad7ae4.md) — Accesses the data that a block buffer represents.

### Inspecting a Block Buffer

- [`isEmpty`](cmblockbuffer/isempty.md) — A Boolean value that indicates whether the block buffer is empty.

### Accessing the Type Identifier

- [`typeID`](cmblockbuffer/typeid.md) — The type identifier for block buffer objects.

### Data Types

- [`CMBlockBuffer.Error`](cmblockbuffer/error.md) — A structure that defines block buffer errors.
- [`CMBlockBuffer.Flags`](cmblockbuffer/flags.md) — A structure that defines feature and control flags.
- [`CMBlockBuffer.Slice`](cmblockbuffer/slice.md) — A slice of a `CMBlockBuffer` instance.

### Initializers

- [`init(referencing:)`](cmblockbuffer/init(referencing_)~e960e6.md)

### Type Aliases

- [`CMBlockBuffer.T`](cmblockbuffer/t.md)

## Relationships

### Conforms To

- [`CMAttachmentBearerProtocol`](cmattachmentbearerprotocol.md) — A protocol for objects that can carry attachments.
- [`CMBlockBufferProtocol`](cmblockbufferprotocol.md) — A protocol for objects that operate on a range of a block buffer.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Data Types

- [`CMBlockBufferProtocol`](cmblockbufferprotocol.md) — A protocol for objects that operate on a range of a block buffer.
