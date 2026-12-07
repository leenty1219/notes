---
title: "CMBlockBufferReplaceDataBytes(with:blockBuffer:offsetIntoDestination:dataLength:)"
path: /documentation/coremedia/cmblockbufferreplacedatabytes(with:blockbuffer:offsetintodestination:datalength:)
url: https://developer.apple.com/documentation/coremedia/cmblockbufferreplacedatabytes(with:blockbuffer:offsetintodestination:datalength:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMBlockBufferReplaceDataBytes(with:blockBuffer:offsetIntoDestination:dataLength:)

*Function*

Copies bytes from a given memory block into a block buffer replacing bytes in the underlying data blocks.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMBlockBufferReplaceDataBytes(with sourceBytes: UnsafeRawPointer, blockBuffer destinationBuffer: CMBlockBuffer, offsetIntoDestination: Int, dataLength: Int) -> OSStatus
```

## Parameters

- `sourceBytes`: Memory block from which bytes are copied into the destination `CMBlockBuffer`.
- `destinationBuffer`: `CMBlockBuffer` whose range of bytes will be replaced by the `sourceBytes`.
- `offsetIntoDestination`: Offset within the destination `CMBlockBuffer` at which replacement should begin.
- `dataLength`: Number of bytes to be replaced, starting at `offsetIntoDestination`, in the `destinationBuffer`.

## Return Value

Returns `kCMBlockBufferNoErr` if the replacement succeeded, returns an error otherwise.

## Discussion

This function is used to replace bytes in a `CMBlockBuffer's` memory blocks with those from a provided piece of memory. It deals with the possibility of the destination range of data being noncontiguous. `CMBlockBufferAssureBlockMemory`() is called on the given `CMBlockBuffer`. If desired range is subsequently not accessible in the `CMBlockBuffer`, an error is returned and the contents of the `CMBlockBuffer` are untouched.

## See Also

### Modifying a Block Buffer

- [`CMBlockBufferAppendMemoryBlock(_:memoryBlock:length:blockAllocator:customBlockSource:offsetToData:dataLength:flags:)`](cmblockbufferappendmemoryblock(__memoryblock_length_blockallocator_customblocksource_offsettodata_datalength_flags_)~bbb2a3.md) — Adds a memory block to an existing block buffer.
- [`CMBlockBufferAppendBufferReference(_:targetBBuf:offsetToData:dataLength:flags:)`](cmblockbufferappendbufferreference(__targetbbuf_offsettodata_datalength_flags_)~4be879.md) — Adds a reference to an existing block buffer.
- [`CMBlockBufferAssureBlockMemory(_:)`](cmblockbufferassureblockmemory(__)~57fec0.md) — Assures that the system allocates memory for all memory blocks in a block buffer.
- [`CMBlockBufferAccessDataBytes(_:atOffset:length:temporaryBlock:returnedPointerOut:)`](cmblockbufferaccessdatabytes(__atoffset_length_temporaryblock_returnedpointerout_)~141dab.md) — Accesses potentially noncontiguous data in a block buffer.
- [`CMBlockBufferCopyDataBytes(_:atOffset:dataLength:destination:)`](cmblockbuffercopydatabytes(__atoffset_datalength_destination_)~840d15.md) — Copies bytes from a block buffer into a provided memory area.
- [`CMBlockBufferFillDataBytes(with:blockBuffer:offsetIntoDestination:dataLength:)`](cmblockbufferfilldatabytes(with_blockbuffer_offsetintodestination_datalength_)~ad7452.md) — Fills the destination buffer with the specified data byte.
