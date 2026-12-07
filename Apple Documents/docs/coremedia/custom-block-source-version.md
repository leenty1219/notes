---
title: "Custom Block Source Version"
path: /documentation/coremedia/custom-block-source-version
url: https://developer.apple.com/documentation/coremedia/custom-block-source-version
kind: collectionGroup
module: Core Media
---

# Custom Block Source Version

*API Collection*

A custom block source version identifier.

## Topics

### Constants

- [`kCMBlockBufferCustomBlockSourceVersion`](kcmblockbuffercustomblocksourceversion.md) — The value is the block source version.

## See Also

### Creating a Block Buffer

- [`CMBlockBufferCreateEmpty(allocator:capacity:flags:blockBufferOut:)`](cmblockbuffercreateempty(allocator_capacity_flags_blockbufferout_)~9c83b4.md) — Creates an empty block buffer.
- [`CMBlockBufferCreateWithMemoryBlock(allocator:memoryBlock:blockLength:blockAllocator:customBlockSource:offsetToData:dataLength:flags:blockBufferOut:)`](cmblockbuffercreatewithmemoryblock(allocator_memoryblock_blocklength_blockallocator_customblocksource_offsettodata_datal~597ae4.md) — Creates a block buffer that’s backed by a memory block.
- [`CMBlockBufferCreateWithBufferReference(allocator:referenceBuffer:offsetToData:dataLength:flags:blockBufferOut:)`](cmblockbuffercreatewithbufferreference(allocator_referencebuffer_offsettodata_datalength_flags_blockbufferout_)~d24a5d.md) — Creates a block buffer that refers to another block buffer object.
- [`CMBlockBufferCreateContiguous(allocator:sourceBuffer:blockAllocator:customBlockSource:offsetToData:dataLength:flags:blockBufferOut:)`](cmblockbuffercreatecontiguous(allocator_sourcebuffer_blockallocator_customblocksource_offsettodata_datalength_flags_bloc~ec5862.md) — Creates a block buffer that contains a contiguous copy of, or reference to, the data specified by the parameters.
- [`CMBlockBufferFlags`](cmblockbufferflags.md) — A type for flags that control behaviors and features of block buffer APIs.
- [Block Buffer Flags](block-buffer-flags.md) — An enumeration of flags that control behaviors and features of block buffer APIs.
- [`CMBlockBufferCustomBlockSource`](cmblockbuffercustomblocksource.md) — A structure to support custom memory allocation and deallocation for a block used in a block buffer.
