---
title: "AVVideoCodecType"
path: /documentation/avfoundation/avvideocodectype
url: https://developer.apple.com/documentation/avfoundation/avvideocodectype
kind: struct
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVVideoCodecType

*Structure*

A set of constants that describe the codecs the system supports for video capture.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct AVVideoCodecType
```

## Mentioned in

- [Recording movies in alternative formats](recording-movies-in-alternative-formats.md)

## Topics

### Video codecs

- [`h264`](avvideocodectype/h264.md) — The H.264 video codec.
- [`hevc`](avvideocodectype/hevc.md) — The HEVC video codec.
- [`hevcWithAlpha`](avvideocodectype/hevcwithalpha.md) — The HEVC video codec that supports an alpha channel.
- [`jpeg`](avvideocodectype/jpeg.md) — The JPEG video codec.
- [`JPEGXL`](avvideocodectype/jpegxl.md) — The JPEG XL video codec.
- [`proRes422`](avvideocodectype/prores422.md) — The Apple ProRes 422 video codec.
- [`proRes422LT`](avvideocodectype/prores422lt.md) — The Apple ProRes 422 LT video codec.
- [`proRes422HQ`](avvideocodectype/prores422hq.md) — The Apple ProRes 422 HQ video codec.
- [`proRes422Proxy`](avvideocodectype/prores422proxy.md) — The Apple ProRes 422 Proxy video codec.
- [`proRes4444`](avvideocodectype/prores4444.md) — The Apple ProRes 4444 video codec.
- [`proResRAW`](avvideocodectype/proresraw.md)
- [`proResRAWHQ`](avvideocodectype/proresrawhq.md)
- [`appleProRes4444XQ`](avvideocodectype/appleprores4444xq.md) — The Apple ProRes 4444 XQ video codec.

### Deprecated

- [`AVVideoCodecH264`](avvideocodech264.md) — A key to access the name of the H.264 codec for compressing video. *(deprecated)*
- [`AVVideoCodecHEVC`](avvideocodechevc.md) — A key to access the name of the HEVC codec used to encode the video. *(deprecated)*
- [`AVVideoCodecJPEG`](avvideocodecjpeg.md) — A key to access the name of the JPEG codec for compressing video. *(deprecated)*
- [`AVVideoCodecAppleProRes422`](avvideocodecappleprores422.md) — A key to access the name of the Apple ProRes422 codec used to encode the video. *(deprecated)*
- [`AVVideoCodecAppleProRes4444`](avvideocodecappleprores4444.md) — A key to access the name of the Apple ProRes4444 codec used to encode the video. *(deprecated)*

### Initializers

- [`init(rawValue:)`](avvideocodectype/init(rawvalue_)~856649.md) — Creates a codec type from its raw string value.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Video codecs

- [`AVVideoCodecKey`](avvideocodeckey.md) — A key to access the name of the codec for compressing video.
