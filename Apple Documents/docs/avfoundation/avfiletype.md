---
title: "AVFileType"
path: /documentation/avfoundation/avfiletype
url: https://developer.apple.com/documentation/avfoundation/avfiletype
kind: struct
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVFileType

*Structure*

The uniform type identifiers for various file formats.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct AVFileType
```

## Mentioned in

- [Exporting video to alternative formats](exporting-video-to-alternative-formats.md)

## Topics

### File types

- [`AHAP`](avfiletype/ahap.md) — The UTI for the Apple Haptics Audio Pattern file format.
- [`SCC`](avfiletype/scc.md) — The UTI for the Scenarist closed-caption file format.
- [`ac3`](avfiletype/ac3.md) — The UTI for the AC3 audio file format.
- [`aifc`](avfiletype/aifc.md) — The UTI for the AIFC audio file format.
- [`aiff`](avfiletype/aiff.md) — The UTI for the AIFF audio file format.
- [`amr`](avfiletype/amr.md) — The UTI for the adaptive multirate audio file format.
- [`appleiTT`](avfiletype/appleitt.md) — The UTI for the Apple iTT caption file format.
- [`au`](avfiletype/au.md) — The UTI for the Sun/NeXT audio file format.
- [`avci`](avfiletype/avci.md) — The UTI for the high-efficiency image file format that contains H.264 compressed images.
- [`caf`](avfiletype/caf.md) — The UTI for the Core Audio Format.
- [`dcm`](avfiletype/dcm.md) — A UTI for the Digital Imaging and Communications in Medicine (DICOM) file format.
- [`dng`](avfiletype/dng.md) — The UTI for the Adobe Digital Negative file format.
- [`eac3`](avfiletype/eac3.md) — The UTI for the enhanced AC3 audio file format.
- [`heic`](avfiletype/heic.md) — The UTI for the high-efficiency image file format that contains HEVC compressed images.
- [`heif`](avfiletype/heif.md) — The UTI for the high-efficiency image file format that contains compressed images from any codec.
- [`jpg`](avfiletype/jpg.md) — The UTI for the JPEG (JFIF) format.
- [`m4a`](avfiletype/m4a.md) — The UTI for the Apple m4a audio file format.
- [`m4v`](avfiletype/m4v.md) — The UTI for the iTunes video file format.
- [`mobile3GPP2`](avfiletype/mobile3gpp2.md) — The UTI for the 3GPP2 file format.
- [`mobile3GPP`](avfiletype/mobile3gpp.md) — The UTI for the 3GPP file format.
- [`mov`](avfiletype/mov.md) — The UTI for the QuickTime movie file format.
- [`mp3`](avfiletype/mp3.md) — The UTI for the MPEG Audio Layer III file format.
- [`mp4`](avfiletype/mp4.md) — The UTI for the MPEG-4 file format.
- [`qta`](avfiletype/qta.md) — A UTI for the QuickTime audio file format
- [`tif`](avfiletype/tif.md) — The UTI for the tagged image file format.
- [`wav`](avfiletype/wav.md) — The UTI for the WAVE audio file format.

### Initializers

- [`init(_:)`](avfiletype/init(__)~00a2b9.md) — Creates a file type with a string.
- [`init(rawValue:)`](avfiletype/init(rawvalue_)~856649.md) — Creates a file type from its raw string value.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### File types

- [`AVFileTypeProfile`](avfiletypeprofile.md) — File type profiles for streaming formats.
