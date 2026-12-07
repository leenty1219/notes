---
title: "CMTimeCodeDescriptionFlavor"
path: /documentation/coremedia/cmtimecodedescriptionflavor
url: https://developer.apple.com/documentation/coremedia/cmtimecodedescriptionflavor
kind: struct
module: Core Media
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimeCodeDescriptionFlavor

*Structure*

Types that represent time code format descriptions.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct CMTimeCodeDescriptionFlavor
```

## Topics

### Creating a Timecode Description Flavor

- [`init(_:)`](cmtimecodedescriptionflavor/init(__)~00a2b9.md) — Creates a time code description flavor.
- [`init(rawValue:)`](cmtimecodedescriptionflavor/init(rawvalue_)~856649.md) — Creates a time code description flavor.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Working with Time Code Descriptions

- [`CMTimeCodeFormatDescriptionCreate(allocator:timeCodeFormatType:frameDuration:frameQuanta:flags:extensions:formatDescriptionOut:)`](cmtimecodeformatdescriptioncreate(allocator_timecodeformattype_frameduration_framequanta_flags_extensions_formatdescript~176bf7.md) — Creates a format description for time code media.
- [`CMTimeCodeFormatDescriptionGetFrameDuration(_:)`](cmtimecodeformatdescriptiongetframeduration(__)~92bc6f.md) — Returns the duration of each frame.
- [`CMTimeCodeFormatDescriptionGetFrameQuanta(_:)`](cmtimecodeformatdescriptiongetframequanta(__)~c77385.md) — Returns the frames per second for a time code, or frames per tick in counter mode.
- [`CMTimeCodeFormatDescriptionGetTimeCodeFlags(_:)`](cmtimecodeformatdescriptiongettimecodeflags(__)~e2fb08.md) — Returns time code flags.
- [`CMTimeCodeFormatDescriptionCopyAsBigEndianTimeCodeDescriptionBlockBuffer(allocator:timeCodeFormatDescription:flavor:blockBufferOut:)`](cmtimecodeformatdescriptioncopyasbigendiantimecodedescriptionblockbuffer(allocator_timecodeformatdescription_flavor_bloc~6fc036.md) — Copies the contents of a time code format description to a buffer in big-endian byte order.
- [`CMTimeCodeFormatDescriptionCreateFromBigEndianTimeCodeDescriptionBlockBuffer(allocator:bigEndianTimeCodeDescriptionBlockBuffer:flavor:formatDescriptionOut:)`](cmtimecodeformatdescriptioncreatefrombigendiantimecodedescriptionblockbuffer(allocator_bigendiantimecodedescriptionblock~bdac96.md) — Creates a time code format description from a big-endian time code description data structure in a buffer.
- [`CMTimeCodeFormatDescriptionCreateFromBigEndianTimeCodeDescriptionData(allocator:bigEndianTimeCodeDescriptionData:size:flavor:formatDescriptionOut:)`](cmtimecodeformatdescriptioncreatefrombigendiantimecodedescriptiondata(allocator_bigendiantimecodedescriptiondata_size_fl~c223d8.md) — Creates a time code format description from a big-endian time code description structure.
- [`CMSwapBigEndianTimeCodeDescriptionToHost(_:_:)`](cmswapbigendiantimecodedescriptiontohost(____)~6aa1a3.md) — Converts a time code description data structure from big-endian to host-endian, in place.
- [`CMSwapHostEndianTimeCodeDescriptionToBig(_:_:)`](cmswaphostendiantimecodedescriptiontobig(____)~b7c1d8.md) — Converts a time code description data structure from host-endian to big-endian, in place.
