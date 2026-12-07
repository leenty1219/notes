---
title: "CMSwapBigEndianTimeCodeDescriptionToHost(_:_:)"
path: /documentation/coremedia/cmswapbigendiantimecodedescriptiontohost(_:_:)
url: https://developer.apple.com/documentation/coremedia/cmswapbigendiantimecodedescriptiontohost(_:_:)
kind: func
module: Core Media
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSwapBigEndianTimeCodeDescriptionToHost(_:_:)

*Function*

Converts a time code description data structure from big-endian to host-endian, in place.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMSwapBigEndianTimeCodeDescriptionToHost(_ timeCodeDescriptionData: UnsafeMutablePointer<UInt8>, _ timeCodeDescriptionSize: Int) -> OSStatus
```

## Parameters

- `timeCodeDescriptionData`: TimeCodeDescription data structure in big-endian byte ordering to be converted to host-endian byte ordering.
- `timeCodeDescriptionSize`: Size of TimeCodeDescription data structure.

## See Also

### Working with Time Code Descriptions

- [`CMTimeCodeDescriptionFlavor`](cmtimecodedescriptionflavor.md) — Types that represent time code format descriptions.
- [`CMTimeCodeFormatDescriptionCreate(allocator:timeCodeFormatType:frameDuration:frameQuanta:flags:extensions:formatDescriptionOut:)`](cmtimecodeformatdescriptioncreate(allocator_timecodeformattype_frameduration_framequanta_flags_extensions_formatdescript~176bf7.md) — Creates a format description for time code media.
- [`CMTimeCodeFormatDescriptionGetFrameDuration(_:)`](cmtimecodeformatdescriptiongetframeduration(__)~92bc6f.md) — Returns the duration of each frame.
- [`CMTimeCodeFormatDescriptionGetFrameQuanta(_:)`](cmtimecodeformatdescriptiongetframequanta(__)~c77385.md) — Returns the frames per second for a time code, or frames per tick in counter mode.
- [`CMTimeCodeFormatDescriptionGetTimeCodeFlags(_:)`](cmtimecodeformatdescriptiongettimecodeflags(__)~e2fb08.md) — Returns time code flags.
- [`CMTimeCodeFormatDescriptionCopyAsBigEndianTimeCodeDescriptionBlockBuffer(allocator:timeCodeFormatDescription:flavor:blockBufferOut:)`](cmtimecodeformatdescriptioncopyasbigendiantimecodedescriptionblockbuffer(allocator_timecodeformatdescription_flavor_bloc~6fc036.md) — Copies the contents of a time code format description to a buffer in big-endian byte order.
- [`CMTimeCodeFormatDescriptionCreateFromBigEndianTimeCodeDescriptionBlockBuffer(allocator:bigEndianTimeCodeDescriptionBlockBuffer:flavor:formatDescriptionOut:)`](cmtimecodeformatdescriptioncreatefrombigendiantimecodedescriptionblockbuffer(allocator_bigendiantimecodedescriptionblock~bdac96.md) — Creates a time code format description from a big-endian time code description data structure in a buffer.
- [`CMTimeCodeFormatDescriptionCreateFromBigEndianTimeCodeDescriptionData(allocator:bigEndianTimeCodeDescriptionData:size:flavor:formatDescriptionOut:)`](cmtimecodeformatdescriptioncreatefrombigendiantimecodedescriptiondata(allocator_bigendiantimecodedescriptiondata_size_fl~c223d8.md) — Creates a time code format description from a big-endian time code description structure.
- [`CMSwapHostEndianTimeCodeDescriptionToBig(_:_:)`](cmswaphostendiantimecodedescriptiontobig(____)~b7c1d8.md) — Converts a time code description data structure from host-endian to big-endian, in place.
