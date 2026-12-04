---
title: "CMTimeCodeFormatDescriptionCopyAsBigEndianTimeCodeDescriptionBlockBuffer(allocator:timeCodeFormatDescription:flavor:blockBufferOut:)"
path: /documentation/coremedia/cmtimecodeformatdescriptioncopyasbigendiantimecodedescriptionblockbuffer(allocator:timecodeformatdescription:flavor:blockbufferout:)
url: https://developer.apple.com/documentation/coremedia/cmtimecodeformatdescriptioncopyasbigendiantimecodedescriptionblockbuffer(allocator:timecodeformatdescription:flavor:blockbufferout:)
kind: func
module: Core Media
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimeCodeFormatDescriptionCopyAsBigEndianTimeCodeDescriptionBlockBuffer(allocator:timeCodeFormatDescription:flavor:blockBufferOut:)

*Function*

Copies the contents of a time code format description to a buffer in big-endian byte order.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimeCodeFormatDescriptionCopyAsBigEndianTimeCodeDescriptionBlockBuffer(allocator: CFAllocator?, timeCodeFormatDescription: CMTimeCodeFormatDescription, flavor: CMTimeCodeDescriptionFlavor?, blockBufferOut: UnsafeMutablePointer<CMBlockBuffer?>) -> OSStatus
```

## Parameters

- `allocator`: Allocator to use for allocating the CMBlockBuffer object. May be NULL.
- `timeCodeFormatDescription`: CMTimeCodeFormatDescription to be copied.
- `flavor`: Reserved for future use. Pass NULL for QuickTime Movie or ISO flavor.
- `blockBufferOut`: Receives new CMBlockBuffer containing TimeCodeDescription data structure in big-endian byte ordering.

## Discussion

On return, the caller owns the returned CMBlockBuffer, and must release it when done with it.

> **Note**
>
>  The dataRefIndex field of the SampleDescription is intentionally filled with garbage values (0xFFFF).  The caller must overwrite these values with a valid dataRefIndex if writing the SampleDescription to a QuickTime/ISO file.

## See Also

### Working with Time Code Descriptions

- [`CMTimeCodeDescriptionFlavor`](cmtimecodedescriptionflavor.md) — Types that represent time code format descriptions.
- [`CMTimeCodeFormatDescriptionCreate(allocator:timeCodeFormatType:frameDuration:frameQuanta:flags:extensions:formatDescriptionOut:)`](cmtimecodeformatdescriptioncreate(allocator_timecodeformattype_frameduration_framequanta_flags_extensions_formatdescript~176bf7.md) — Creates a format description for time code media.
- [`CMTimeCodeFormatDescriptionGetFrameDuration(_:)`](cmtimecodeformatdescriptiongetframeduration(__)~92bc6f.md) — Returns the duration of each frame.
- [`CMTimeCodeFormatDescriptionGetFrameQuanta(_:)`](cmtimecodeformatdescriptiongetframequanta(__)~c77385.md) — Returns the frames per second for a time code, or frames per tick in counter mode.
- [`CMTimeCodeFormatDescriptionGetTimeCodeFlags(_:)`](cmtimecodeformatdescriptiongettimecodeflags(__)~e2fb08.md) — Returns time code flags.
- [`CMTimeCodeFormatDescriptionCreateFromBigEndianTimeCodeDescriptionBlockBuffer(allocator:bigEndianTimeCodeDescriptionBlockBuffer:flavor:formatDescriptionOut:)`](cmtimecodeformatdescriptioncreatefrombigendiantimecodedescriptionblockbuffer(allocator_bigendiantimecodedescriptionblock~bdac96.md) — Creates a time code format description from a big-endian time code description data structure in a buffer.
- [`CMTimeCodeFormatDescriptionCreateFromBigEndianTimeCodeDescriptionData(allocator:bigEndianTimeCodeDescriptionData:size:flavor:formatDescriptionOut:)`](cmtimecodeformatdescriptioncreatefrombigendiantimecodedescriptiondata(allocator_bigendiantimecodedescriptiondata_size_fl~c223d8.md) — Creates a time code format description from a big-endian time code description structure.
- [`CMSwapBigEndianTimeCodeDescriptionToHost(_:_:)`](cmswapbigendiantimecodedescriptiontohost(____)~6aa1a3.md) — Converts a time code description data structure from big-endian to host-endian, in place.
- [`CMSwapHostEndianTimeCodeDescriptionToBig(_:_:)`](cmswaphostendiantimecodedescriptiontobig(____)~b7c1d8.md) — Converts a time code description data structure from host-endian to big-endian, in place.
