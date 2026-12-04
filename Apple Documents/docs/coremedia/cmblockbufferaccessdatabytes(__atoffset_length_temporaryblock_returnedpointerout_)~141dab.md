---
title: "CMBlockBufferAccessDataBytes(_:atOffset:length:temporaryBlock:returnedPointerOut:)"
path: /documentation/coremedia/cmblockbufferaccessdatabytes(_:atoffset:length:temporaryblock:returnedpointerout:)
url: https://developer.apple.com/documentation/coremedia/cmblockbufferaccessdatabytes(_:atoffset:length:temporaryblock:returnedpointerout:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMBlockBufferAccessDataBytes(_:atOffset:length:temporaryBlock:returnedPointerOut:)

*Function*

Accesses potentially noncontiguous data in a block buffer.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMBlockBufferAccessDataBytes(_ theBuffer: CMBlockBuffer, atOffset offset: Int, length: Int, temporaryBlock: UnsafeMutableRawPointer, returnedPointerOut: UnsafeMutablePointer<UnsafeMutablePointer<CChar>?>) -> OSStatus
```

## Parameters

- `theBuffer`: `CMBlockBuffer` to operate on. Must not be `NULL`.
- `offset`: Offset within the `CMBlockBuffer's` offset range.
- `length`: Desired number of bytes to access at offset.
- `temporaryBlock`: A piece of memory, assumed to be at least `length` bytes in size. Must not be `NULL`
- `returnedPointerOut`: Receives `NULL` if the desired amount of data could not be accessed at the given offset. Receives non-`NULL` if it could. The value returned is either a direct pointer into the `CMBlockBuffer` or to the `temporaryBlock`. Must not be `NULL`.

## Return Value

Returns `kCMBlockBufferNoErr` if the desired amount of data could be accessed at the given offset.

## Discussion

This routine is use for accessing contiguous and noncontiguous data. If the data is contiguous, the routine will return a pointer to the given `CMBlockBuffer`.  If the data is not contiguous, the routine will copy the data into a temporary block and a pointer to this block will be returned.

## See Also

### Modifying a Block Buffer

- [`CMBlockBufferAppendMemoryBlock(_:memoryBlock:length:blockAllocator:customBlockSource:offsetToData:dataLength:flags:)`](cmblockbufferappendmemoryblock(__memoryblock_length_blockallocator_customblocksource_offsettodata_datalength_flags_)~bbb2a3.md) — Adds a memory block to an existing block buffer.
- [`CMBlockBufferAppendBufferReference(_:targetBBuf:offsetToData:dataLength:flags:)`](cmblockbufferappendbufferreference(__targetbbuf_offsettodata_datalength_flags_)~4be879.md) — Adds a reference to an existing block buffer.
- [`CMBlockBufferAssureBlockMemory(_:)`](cmblockbufferassureblockmemory(__)~57fec0.md) — Assures that the system allocates memory for all memory blocks in a block buffer.
- [`CMBlockBufferCopyDataBytes(_:atOffset:dataLength:destination:)`](cmblockbuffercopydatabytes(__atoffset_datalength_destination_)~840d15.md) — Copies bytes from a block buffer into a provided memory area.
- [`CMBlockBufferReplaceDataBytes(with:blockBuffer:offsetIntoDestination:dataLength:)`](cmblockbufferreplacedatabytes(with_blockbuffer_offsetintodestination_datalength_)~9ffc22.md) — Copies bytes from a given memory block into a block buffer replacing bytes in the underlying data blocks.
- [`CMBlockBufferFillDataBytes(with:blockBuffer:offsetIntoDestination:dataLength:)`](cmblockbufferfilldatabytes(with_blockbuffer_offsetintodestination_datalength_)~ad7452.md) — Fills the destination buffer with the specified data byte.
