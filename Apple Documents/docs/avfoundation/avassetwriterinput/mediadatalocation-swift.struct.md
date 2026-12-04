---
title: "AVAssetWriterInput.MediaDataLocation"
path: /documentation/avfoundation/avassetwriterinput/mediadatalocation-swift.struct
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinput/mediadatalocation-swift.struct
kind: struct
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# AVAssetWriterInput.MediaDataLocation

*Structure*

A structure that indicates how to lay out and interleave media data.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
struct MediaDataLocation
```

## Topics

### Media data locations

- [`interleavedWithMainMediaData`](mediadatalocation-swift.struct/interleavedwithmainmediadata.md) — A value that indicates to interleave the input’s media data with other media data.
- [`beforeMainMediaDataNotInterleaved`](mediadatalocation-swift.struct/beforemainmediadatanotinterleaved.md) — A value that indicates to use noninterleaved data, and write it before interleaved data.
- [`sparselyInterleavedWithMainMediaData`](mediadatalocation-swift.struct/sparselyinterleavedwithmainmediadata.md) — Indicates that there may be large segments of time without any media data from this track. When mediaDataLocation is set to this value, AVAssetWriter will interleave the media data, but will not wait for media data from this track to ach...

### Initializers

- [`init(rawValue:)`](mediadatalocation-swift.struct/init(rawvalue_)~856649.md) — Creates a location with a string value.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring media data layout

- [`preferredMediaChunkAlignment`](preferredmediachunkalignment.md) — The boundary, in bytes, for aligning media chunks.
- [`preferredMediaChunkDuration`](preferredmediachunkduration.md) — The duration to use for each chunk of sample data in the output file.
- [`sampleReferenceBaseURL`](samplereferencebaseurl.md) — The base URL sample references are relative to.
- [`mediaDataLocation`](mediadatalocation-swift.property.md) — Specifies how the input lays out and interleaves media data.
