---
title: "CMBlockBufferFillDataBytes(with:blockBuffer:offsetIntoDestination:dataLength:)"
path: /documentation/coremedia/cmblockbufferfilldatabytes(with:blockbuffer:offsetintodestination:datalength:)
url: https://developer.apple.com/documentation/coremedia/cmblockbufferfilldatabytes(with:blockbuffer:offsetintodestination:datalength:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMBlockBufferFillDataBytes(with:blockBuffer:offsetIntoDestination:dataLength:)

*Function*

Fills the destination buffer with the specified data byte.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMBlockBufferFillDataBytes(with fillByte: CChar, blockBuffer destinationBuffer: CMBlockBuffer, offsetIntoDestination: Int, dataLength: Int) -> OSStatus
```

## Parameters

- `fillByte`: The data byte with which to fill the destination buffer.
- `destinationBuffer`: `CMBlockBuffer` into which the data bytes are filled.
- `offsetIntoDestination`: Start of data area for the buffer.
- `dataLength`: Length of the valid data area for the buffer.

## Return Value

Returns `kCMBlockBufferNoErr` if successful.

## See Also

### Modifying a Block Buffer

- [`CMBlockBufferAppendMemoryBlock(_:memoryBlock:length:blockAllocator:customBlockSource:offsetToData:dataLength:flags:)`](cmblockbufferappendmemoryblock(__memoryblock_length_blockallocator_customblocksource_offsettodata_datalength_flags_)~bbb2a3.md) — Adds a memory block to an existing block buffer.
- [`CMBlockBufferAppendBufferReference(_:targetBBuf:offsetToData:dataLength:flags:)`](cmblockbufferappendbufferreference(__targetbbuf_offsettodata_datalength_flags_)~4be879.md) — Adds a reference to an existing block buffer.
- [`CMBlockBufferAssureBlockMemory(_:)`](cmblockbufferassureblockmemory(__)~57fec0.md) — Assures that the system allocates memory for all memory blocks in a block buffer.
- [`CMBlockBufferAccessDataBytes(_:atOffset:length:temporaryBlock:returnedPointerOut:)`](cmblockbufferaccessdatabytes(__atoffset_length_temporaryblock_returnedpointerout_)~141dab.md) — Accesses potentially noncontiguous data in a block buffer.
- [`CMBlockBufferCopyDataBytes(_:atOffset:dataLength:destination:)`](cmblockbuffercopydatabytes(__atoffset_datalength_destination_)~840d15.md) — Copies bytes from a block buffer into a provided memory area.
- [`CMBlockBufferReplaceDataBytes(with:blockBuffer:offsetIntoDestination:dataLength:)`](cmblockbufferreplacedatabytes(with_blockbuffer_offsetintodestination_datalength_)~9ffc22.md) — Copies bytes from a given memory block into a block buffer replacing bytes in the underlying data blocks.
