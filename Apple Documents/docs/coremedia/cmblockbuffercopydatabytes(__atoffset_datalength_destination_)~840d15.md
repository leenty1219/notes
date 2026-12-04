---
title: "CMBlockBufferCopyDataBytes(_:atOffset:dataLength:destination:)"
path: /documentation/coremedia/cmblockbuffercopydatabytes(_:atoffset:datalength:destination:)
url: https://developer.apple.com/documentation/coremedia/cmblockbuffercopydatabytes(_:atoffset:datalength:destination:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMBlockBufferCopyDataBytes(_:atOffset:dataLength:destination:)

*Function*

Copies bytes from a block buffer into a provided memory area.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMBlockBufferCopyDataBytes(_ theSourceBuffer: CMBlockBuffer, atOffset offsetToData: Int, dataLength: Int, destination: UnsafeMutableRawPointer) -> OSStatus
```

## Parameters

- `theSourceBuffer`: The buffer from which data will be copied into the destination.
- `offsetToData`: Offset within the source `CMBlockBuffer` at which the copy should begin.
- `dataLength`: Number of bytes to copy, starting at `offsetToData`, within the source `CMBlockBuffer`. Must not be zero.
- `destination`: Memory into which the data should be copied.

## Return Value

Returns `kCMBlockBufferNoErr` if the copy succeeded, returns an error otherwise.

## Discussion

This function is used to copy bytes out of a `CMBlockBuffer` into a provided piece of memory. It deals with the possibility of the desired range of data being noncontiguous. The function assumes that the memory at the destination is sufficient to hold the data. If `dataLength` bytes of data are not available in the `CMBlockBuffer`, an error is returned and the contents of the destination are undefined.

## See Also

### Modifying a Block Buffer

- [`CMBlockBufferAppendMemoryBlock(_:memoryBlock:length:blockAllocator:customBlockSource:offsetToData:dataLength:flags:)`](cmblockbufferappendmemoryblock(__memoryblock_length_blockallocator_customblocksource_offsettodata_datalength_flags_)~bbb2a3.md) — Adds a memory block to an existing block buffer.
- [`CMBlockBufferAppendBufferReference(_:targetBBuf:offsetToData:dataLength:flags:)`](cmblockbufferappendbufferreference(__targetbbuf_offsettodata_datalength_flags_)~4be879.md) — Adds a reference to an existing block buffer.
- [`CMBlockBufferAssureBlockMemory(_:)`](cmblockbufferassureblockmemory(__)~57fec0.md) — Assures that the system allocates memory for all memory blocks in a block buffer.
- [`CMBlockBufferAccessDataBytes(_:atOffset:length:temporaryBlock:returnedPointerOut:)`](cmblockbufferaccessdatabytes(__atoffset_length_temporaryblock_returnedpointerout_)~141dab.md) — Accesses potentially noncontiguous data in a block buffer.
- [`CMBlockBufferReplaceDataBytes(with:blockBuffer:offsetIntoDestination:dataLength:)`](cmblockbufferreplacedatabytes(with_blockbuffer_offsetintodestination_datalength_)~9ffc22.md) — Copies bytes from a given memory block into a block buffer replacing bytes in the underlying data blocks.
- [`CMBlockBufferFillDataBytes(with:blockBuffer:offsetIntoDestination:dataLength:)`](cmblockbufferfilldatabytes(with_blockbuffer_offsetintodestination_datalength_)~ad7452.md) — Fills the destination buffer with the specified data byte.
