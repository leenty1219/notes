---
title: "CMBlockBufferCreateContiguous(allocator:sourceBuffer:blockAllocator:customBlockSource:offsetToData:dataLength:flags:blockBufferOut:)"
path: /documentation/coremedia/cmblockbuffercreatecontiguous(allocator:sourcebuffer:blockallocator:customblocksource:offsettodata:datalength:flags:blockbufferout:)
url: https://developer.apple.com/documentation/coremedia/cmblockbuffercreatecontiguous(allocator:sourcebuffer:blockallocator:customblocksource:offsettodata:datalength:flags:blockbufferout:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMBlockBufferCreateContiguous(allocator:sourceBuffer:blockAllocator:customBlockSource:offsetToData:dataLength:flags:blockBufferOut:)

*Function*

Creates a block buffer that contains a contiguous copy of, or reference to, the data specified by the parameters.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMBlockBufferCreateContiguous(allocator structureAllocator: CFAllocator?, sourceBuffer: CMBlockBuffer, blockAllocator: CFAllocator?, customBlockSource: UnsafePointer<CMBlockBufferCustomBlockSource>?, offsetToData: Int, dataLength: Int, flags: CMBlockBufferFlags, blockBufferOut: UnsafeMutablePointer<CMBlockBuffer?>) -> OSStatus
```

## Parameters

- `structureAllocator`: Allocator to use for allocating the `CMBlockBuffer` object. `NULL` will cause the default allocator to be used.
- `sourceBuffer`: `CMBlockBuffer` from which data will be copied or referenced. Must not be `NULL` or empty.
- `blockAllocator`: Allocator to be used for allocating the memory block if a contiguous copy of the data is to be made. Passing `NULL` will cause the default allocator (as set at the time of the call) to be used.
- `customBlockSource`: If non-`NULL`, it will be used for the allocation and freeing of the memory block (the `blockAllocator` parameter is ignored). If provided, and the parameter `kCMBlockBufferAlwaysCopyDataFlag` is set, `customBlockSource’s`  `AllocateBlock()` routine must be non-`NULL`. Allocate will be called once, if successful, when the memory block is allocated. [`FreeBlock`](cmblockbuffercustomblocksource/freeblock.md) will be called once when the `CMBlockBuffer` is disposed.
- `offsetToData`: Offset within the source `CMBlockBuffer` at which the new `CMBlockBuffer` should obtain data.
- `dataLength`: Number of relevant data bytes, starting at `offsetToData`, within the source `CMBlockBuffer`. If zero, the target buffer’s total available `dataLength` (starting at offsetToData) will be referenced.
- `flags`: Feature and control flags.
- `blockBufferOut`: Receives newly-created `CMBlockBuffer` object with a retain count of 1. Must not be  `NULL`.

## Return Value

Returns `kCMBlockBufferNoErr` if successful.

## Discussion

Produces a `CMBlockBuffer` containing a contiguous copy of or reference to the data specified by the parameters. The resulting new `CMBlockBuffer` may contain an allocated copy of the data, or may contain a contiguous `CMBlockBuffer` reference. If the `kCMBlockBufferAlwaysCopyDataFlag` is set in the flags parameter, the resulting `CMBlockBuffer` will contain an allocated copy of the data rather than a reference to the `SourceBuffer`.

## See Also

### Creating a Block Buffer

- [`CMBlockBufferCreateEmpty(allocator:capacity:flags:blockBufferOut:)`](cmblockbuffercreateempty(allocator_capacity_flags_blockbufferout_)~9c83b4.md) — Creates an empty block buffer.
- [`CMBlockBufferCreateWithMemoryBlock(allocator:memoryBlock:blockLength:blockAllocator:customBlockSource:offsetToData:dataLength:flags:blockBufferOut:)`](cmblockbuffercreatewithmemoryblock(allocator_memoryblock_blocklength_blockallocator_customblocksource_offsettodata_datal~597ae4.md) — Creates a block buffer that’s backed by a memory block.
- [`CMBlockBufferCreateWithBufferReference(allocator:referenceBuffer:offsetToData:dataLength:flags:blockBufferOut:)`](cmblockbuffercreatewithbufferreference(allocator_referencebuffer_offsettodata_datalength_flags_blockbufferout_)~d24a5d.md) — Creates a block buffer that refers to another block buffer object.
- [`CMBlockBufferFlags`](cmblockbufferflags.md) — A type for flags that control behaviors and features of block buffer APIs.
- [Block Buffer Flags](block-buffer-flags.md) — An enumeration of flags that control behaviors and features of block buffer APIs.
- [`CMBlockBufferCustomBlockSource`](cmblockbuffercustomblocksource.md) — A structure to support custom memory allocation and deallocation for a block used in a block buffer.
- [Custom Block Source Version](custom-block-source-version.md) — A custom block source version identifier.
