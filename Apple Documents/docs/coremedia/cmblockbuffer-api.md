---
title: "CMBlockBuffer"
path: /documentation/coremedia/cmblockbuffer-api
url: https://developer.apple.com/documentation/coremedia/cmblockbuffer-api
kind: collectionGroup
module: Core Media
---

# CMBlockBuffer

*API Collection*

An object the system uses to move blocks of memory through a processing system.

## Overview

A block buffer is a `CFType` object that represents a contiguous range of data offsets (from zero to [`CMBlockBufferGetDataLength(_:)`](cmblockbuffergetdatalength(__)~90300e.md)) across a possibly noncontiguous memory region. The memory region contains memory blocks and buffer references. The buffer references can in turn refer to additional regions. `CMBlockBuffer` uses [`CMAttachmentBearerProtocol`](cmattachmentbearerprotocol.md) to propagate attachments.

## Topics

### Creating a Block Buffer

- [`CMBlockBufferCreateEmpty(allocator:capacity:flags:blockBufferOut:)`](cmblockbuffercreateempty(allocator_capacity_flags_blockbufferout_)~9c83b4.md) — Creates an empty block buffer.
- [`CMBlockBufferCreateWithMemoryBlock(allocator:memoryBlock:blockLength:blockAllocator:customBlockSource:offsetToData:dataLength:flags:blockBufferOut:)`](cmblockbuffercreatewithmemoryblock(allocator_memoryblock_blocklength_blockallocator_customblocksource_offsettodata_datal~597ae4.md) — Creates a block buffer that’s backed by a memory block.
- [`CMBlockBufferCreateWithBufferReference(allocator:referenceBuffer:offsetToData:dataLength:flags:blockBufferOut:)`](cmblockbuffercreatewithbufferreference(allocator_referencebuffer_offsettodata_datalength_flags_blockbufferout_)~d24a5d.md) — Creates a block buffer that refers to another block buffer object.
- [`CMBlockBufferCreateContiguous(allocator:sourceBuffer:blockAllocator:customBlockSource:offsetToData:dataLength:flags:blockBufferOut:)`](cmblockbuffercreatecontiguous(allocator_sourcebuffer_blockallocator_customblocksource_offsettodata_datalength_flags_bloc~ec5862.md) — Creates a block buffer that contains a contiguous copy of, or reference to, the data specified by the parameters.
- [`CMBlockBufferFlags`](cmblockbufferflags.md) — A type for flags that control behaviors and features of block buffer APIs.
- [Block Buffer Flags](block-buffer-flags.md) — An enumeration of flags that control behaviors and features of block buffer APIs.
- [`CMBlockBufferCustomBlockSource`](cmblockbuffercustomblocksource.md) — A structure to support custom memory allocation and deallocation for a block used in a block buffer.
- [Custom Block Source Version](custom-block-source-version.md) — A custom block source version identifier.

### Modifying a Block Buffer

- [`CMBlockBufferAppendMemoryBlock(_:memoryBlock:length:blockAllocator:customBlockSource:offsetToData:dataLength:flags:)`](cmblockbufferappendmemoryblock(__memoryblock_length_blockallocator_customblocksource_offsettodata_datalength_flags_)~bbb2a3.md) — Adds a memory block to an existing block buffer.
- [`CMBlockBufferAppendBufferReference(_:targetBBuf:offsetToData:dataLength:flags:)`](cmblockbufferappendbufferreference(__targetbbuf_offsettodata_datalength_flags_)~4be879.md) — Adds a reference to an existing block buffer.
- [`CMBlockBufferAssureBlockMemory(_:)`](cmblockbufferassureblockmemory(__)~57fec0.md) — Assures that the system allocates memory for all memory blocks in a block buffer.
- [`CMBlockBufferAccessDataBytes(_:atOffset:length:temporaryBlock:returnedPointerOut:)`](cmblockbufferaccessdatabytes(__atoffset_length_temporaryblock_returnedpointerout_)~141dab.md) — Accesses potentially noncontiguous data in a block buffer.
- [`CMBlockBufferCopyDataBytes(_:atOffset:dataLength:destination:)`](cmblockbuffercopydatabytes(__atoffset_datalength_destination_)~840d15.md) — Copies bytes from a block buffer into a provided memory area.
- [`CMBlockBufferReplaceDataBytes(with:blockBuffer:offsetIntoDestination:dataLength:)`](cmblockbufferreplacedatabytes(with_blockbuffer_offsetintodestination_datalength_)~9ffc22.md) — Copies bytes from a given memory block into a block buffer replacing bytes in the underlying data blocks.
- [`CMBlockBufferFillDataBytes(with:blockBuffer:offsetIntoDestination:dataLength:)`](cmblockbufferfilldatabytes(with_blockbuffer_offsetintodestination_datalength_)~ad7452.md) — Fills the destination buffer with the specified data byte.

### Inspecting a Block Buffer

- [`CMBlockBufferGetDataPointer(_:atOffset:lengthAtOffsetOut:totalLengthOut:dataPointerOut:)`](cmblockbuffergetdatapointer(__atoffset_lengthatoffsetout_totallengthout_datapointerout_)~4ee1b0.md) — Gains access to the data represented by a block buffer.
- [`CMBlockBufferGetDataLength(_:)`](cmblockbuffergetdatalength(__)~90300e.md) — Returns the total length of data that’s accessible by a block buffer.
- [`CMBlockBufferIsRangeContiguous(_:atOffset:length:)`](cmblockbufferisrangecontiguous(__atoffset_length_)~4abaa8.md) — Returns a Boolean value that indicates whether the specified range within a block buffer is contiguous.
- [`CMBlockBufferIsEmpty(_:)`](cmblockbufferisempty(__)~ae0183.md) — Returns a Boolean value that indicates whether the buffer is empty.

### Accessing the Type Identifier

- [`CMBlockBufferGetTypeID()`](cmblockbuffergettypeid().md) — Returns the type identifier for block buffer objects.

### Data Types

- [`CMBlockBuffer`](cmblockbuffer.md) — A reference to a block buffer instance.
- [`CMBlockBufferProtocol`](cmblockbufferprotocol.md) — A protocol for objects that operate on a range of a block buffer.

### Errors

- [Block Buffer Error Codes](block-buffer-error-codes.md) — Error codes that framework operations produce.

## See Also

### Sample Processing

- [CMSampleBuffer](cmsamplebuffer-api.md) — An object that contains zero or more media samples of a uniform media type.
- [CMTaggedBufferGroup](cmtaggedbuffergroup.md) — Objective-C types and interfaces for working with Core Media tagged buffer groups.
- [CMFormatDescription](cmformatdescription-api.md) — A media format descriptor that describes the samples in a sample buffer.
- [CMAttachment](cmattachment-api.md) — Add supporting metadata to sample buffers.
- [`CMTaggedBuffer`](cmtaggedbuffer.md) — An instance of a media buffer containing metadata tags.
- [`CMMutableDataBlockBuffer`](cmmutabledatablockbuffer.md) — A block buffer that provides read-write access to a range of bytes.
- [`CMReadOnlyDataBlockBuffer`](cmreadonlydatablockbuffer.md) — A block buffer that provides read-only access to the a range of bytes.
- [`CMReadySampleBuffer`](cmreadysamplebuffer.md) — Buffer carrying readily available samples of media data.
- [`CMSampleDataReference`](cmsampledatareference.md) — References sample data in at a URL.
- [`CMTaggedDynamicBuffer`](cmtaggeddynamicbuffer.md) — Contains a collection of tags associated with a read-only media buffer.
