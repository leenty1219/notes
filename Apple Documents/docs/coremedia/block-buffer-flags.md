---
title: "Block Buffer Flags"
path: /documentation/coremedia/block-buffer-flags
url: https://developer.apple.com/documentation/coremedia/block-buffer-flags
kind: collectionGroup
module: Core Media
---

# Block Buffer Flags

*API Collection*

An enumeration of flags that control behaviors and features of block buffer APIs.

## Topics

### Constants

- [`kCMBlockBufferAssureMemoryNowFlag`](kcmblockbufferassurememorynowflag.md) — When passed to routines that accept block allocators, causes the memory block to be allocated immediately.
- [`kCMBlockBufferAlwaysCopyDataFlag`](kcmblockbufferalwayscopydataflag.md) — Used with [`CMBlockBuffer`](cmblockbuffer.md) to cause it to always produce an allocated copy of the desired data.
- [`kCMBlockBufferDontOptimizeDepthFlag`](kcmblockbufferdontoptimizedepthflag.md) — Passed to block buffers to suppress reference depth optimization.
- [`kCMBlockBufferPermitEmptyReferenceFlag`](kcmblockbufferpermitemptyreferenceflag.md) — Passed to [`CMBlockBuffer`](cmblockbuffer.md) and [`CMBlockBuffer`](cmblockbuffer.md) to allow references into a `CMBlockBuffer` that may not yet be populated.

## See Also

### Creating a Block Buffer

- [`CMBlockBufferCreateEmpty(allocator:capacity:flags:blockBufferOut:)`](cmblockbuffercreateempty(allocator_capacity_flags_blockbufferout_)~9c83b4.md) — Creates an empty block buffer.
- [`CMBlockBufferCreateWithMemoryBlock(allocator:memoryBlock:blockLength:blockAllocator:customBlockSource:offsetToData:dataLength:flags:blockBufferOut:)`](cmblockbuffercreatewithmemoryblock(allocator_memoryblock_blocklength_blockallocator_customblocksource_offsettodata_datal~597ae4.md) — Creates a block buffer that’s backed by a memory block.
- [`CMBlockBufferCreateWithBufferReference(allocator:referenceBuffer:offsetToData:dataLength:flags:blockBufferOut:)`](cmblockbuffercreatewithbufferreference(allocator_referencebuffer_offsettodata_datalength_flags_blockbufferout_)~d24a5d.md) — Creates a block buffer that refers to another block buffer object.
- [`CMBlockBufferCreateContiguous(allocator:sourceBuffer:blockAllocator:customBlockSource:offsetToData:dataLength:flags:blockBufferOut:)`](cmblockbuffercreatecontiguous(allocator_sourcebuffer_blockallocator_customblocksource_offsettodata_datalength_flags_bloc~ec5862.md) — Creates a block buffer that contains a contiguous copy of, or reference to, the data specified by the parameters.
- [`CMBlockBufferFlags`](cmblockbufferflags.md) — A type for flags that control behaviors and features of block buffer APIs.
- [`CMBlockBufferCustomBlockSource`](cmblockbuffercustomblocksource.md) — A structure to support custom memory allocation and deallocation for a block used in a block buffer.
- [Custom Block Source Version](custom-block-source-version.md) — A custom block source version identifier.
