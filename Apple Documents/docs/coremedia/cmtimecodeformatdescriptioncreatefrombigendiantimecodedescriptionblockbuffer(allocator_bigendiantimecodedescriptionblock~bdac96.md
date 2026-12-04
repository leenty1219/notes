---
title: "CMTimeCodeFormatDescriptionCreateFromBigEndianTimeCodeDescriptionBlockBuffer(allocator:bigEndianTimeCodeDescriptionBlockBuffer:flavor:formatDescriptionOut:)"
path: /documentation/coremedia/cmtimecodeformatdescriptioncreatefrombigendiantimecodedescriptionblockbuffer(allocator:bigendiantimecodedescriptionblockbuffer:flavor:formatdescriptionout:)
url: https://developer.apple.com/documentation/coremedia/cmtimecodeformatdescriptioncreatefrombigendiantimecodedescriptionblockbuffer(allocator:bigendiantimecodedescriptionblockbuffer:flavor:formatdescriptionout:)
kind: func
module: Core Media
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimeCodeFormatDescriptionCreateFromBigEndianTimeCodeDescriptionBlockBuffer(allocator:bigEndianTimeCodeDescriptionBlockBuffer:flavor:formatDescriptionOut:)

*Function*

Creates a time code format description from a big-endian time code description data structure in a buffer.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimeCodeFormatDescriptionCreateFromBigEndianTimeCodeDescriptionBlockBuffer(allocator: CFAllocator?, bigEndianTimeCodeDescriptionBlockBuffer timeCodeDescriptionBlockBuffer: CMBlockBuffer, flavor: CMTimeCodeDescriptionFlavor?, formatDescriptionOut: UnsafeMutablePointer<CMTimeCodeFormatDescription?>) -> OSStatus
```

## Parameters

- `allocator`: Allocator to use for allocating the CMTimeCodeFormatDescription object. May be NULL.
- `timeCodeDescriptionBlockBuffer`: CMBlockBuffer containing TimeCodeDescription data structure in big-endian byte ordering.
- `flavor`: Reserved for future use. Pass NULL for QuickTime Movie or ISO flavor.
- `formatDescriptionOut`: Receives new CMTimeCodeFormatDescription.

## See Also

### Working with Time Code Descriptions

- [`CMTimeCodeDescriptionFlavor`](cmtimecodedescriptionflavor.md) — Types that represent time code format descriptions.
- [`CMTimeCodeFormatDescriptionCreate(allocator:timeCodeFormatType:frameDuration:frameQuanta:flags:extensions:formatDescriptionOut:)`](cmtimecodeformatdescriptioncreate(allocator_timecodeformattype_frameduration_framequanta_flags_extensions_formatdescript~176bf7.md) — Creates a format description for time code media.
- [`CMTimeCodeFormatDescriptionGetFrameDuration(_:)`](cmtimecodeformatdescriptiongetframeduration(__)~92bc6f.md) — Returns the duration of each frame.
- [`CMTimeCodeFormatDescriptionGetFrameQuanta(_:)`](cmtimecodeformatdescriptiongetframequanta(__)~c77385.md) — Returns the frames per second for a time code, or frames per tick in counter mode.
- [`CMTimeCodeFormatDescriptionGetTimeCodeFlags(_:)`](cmtimecodeformatdescriptiongettimecodeflags(__)~e2fb08.md) — Returns time code flags.
- [`CMTimeCodeFormatDescriptionCopyAsBigEndianTimeCodeDescriptionBlockBuffer(allocator:timeCodeFormatDescription:flavor:blockBufferOut:)`](cmtimecodeformatdescriptioncopyasbigendiantimecodedescriptionblockbuffer(allocator_timecodeformatdescription_flavor_bloc~6fc036.md) — Copies the contents of a time code format description to a buffer in big-endian byte order.
- [`CMTimeCodeFormatDescriptionCreateFromBigEndianTimeCodeDescriptionData(allocator:bigEndianTimeCodeDescriptionData:size:flavor:formatDescriptionOut:)`](cmtimecodeformatdescriptioncreatefrombigendiantimecodedescriptiondata(allocator_bigendiantimecodedescriptiondata_size_fl~c223d8.md) — Creates a time code format description from a big-endian time code description structure.
- [`CMSwapBigEndianTimeCodeDescriptionToHost(_:_:)`](cmswapbigendiantimecodedescriptiontohost(____)~6aa1a3.md) — Converts a time code description data structure from big-endian to host-endian, in place.
- [`CMSwapHostEndianTimeCodeDescriptionToBig(_:_:)`](cmswaphostendiantimecodedescriptiontobig(____)~b7c1d8.md) — Converts a time code description data structure from host-endian to big-endian, in place.
