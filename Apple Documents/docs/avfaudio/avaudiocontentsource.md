---
title: "AVAudioContentSource"
path: /documentation/avfaudio/avaudiocontentsource
url: https://developer.apple.com/documentation/avfaudio/avaudiocontentsource
kind: enum
module: AVFAudio
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# AVAudioContentSource

*Enumeration*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
enum AVAudioContentSource
```

## Topics

### Creating a content source

- [`init(rawValue:)`](avaudiocontentsource/init(rawvalue_)~856649.md)

### Identifying audiovisual content

- [`AVAudioContentSource.appleAV_Spatial_Live`](avaudiocontentsource/appleav_spatial_live.md)
- [`AVAudioContentSource.appleAV_Spatial_Offline`](avaudiocontentsource/appleav_spatial_offline.md)
- [`AVAudioContentSource.appleAV_Traditional_Live`](avaudiocontentsource/appleav_traditional_live.md)
- [`AVAudioContentSource.appleAV_Traditional_Offline`](avaudiocontentsource/appleav_traditional_offline.md)
- [`AVAudioContentSource.av_Spatial_Live`](avaudiocontentsource/av_spatial_live.md)
- [`AVAudioContentSource.av_Spatial_Offline`](avaudiocontentsource/av_spatial_offline.md)
- [`AVAudioContentSource.av_Traditional_Live`](avaudiocontentsource/av_traditional_live.md)
- [`AVAudioContentSource.av_Traditional_Offline`](avaudiocontentsource/av_traditional_offline.md)

### Identifying captured content

- [`AVAudioContentSource.appleCapture_Spatial_Enhanced`](avaudiocontentsource/applecapture_spatial_enhanced.md)
- [`AVAudioContentSource.appleCapture_Spatial`](avaudiocontentsource/applecapture_spatial.md)
- [`AVAudioContentSource.appleCapture_Traditional`](avaudiocontentsource/applecapture_traditional.md)
- [`AVAudioContentSource.capture_Spatial_Enhanced`](avaudiocontentsource/capture_spatial_enhanced.md)
- [`AVAudioContentSource.capture_Spatial`](avaudiocontentsource/capture_spatial.md)
- [`AVAudioContentSource.capture_Traditional`](avaudiocontentsource/capture_traditional.md)

### Identifying music content

- [`AVAudioContentSource.appleMusic_Spatial`](avaudiocontentsource/applemusic_spatial.md)
- [`AVAudioContentSource.appleMusic_Traditional`](avaudiocontentsource/applemusic_traditional.md)
- [`AVAudioContentSource.music_Spatial`](avaudiocontentsource/music_spatial.md)
- [`AVAudioContentSource.music_Traditional`](avaudiocontentsource/music_traditional.md)

### Identifying passthrough content

- [`AVAudioContentSource.applePassthrough`](avaudiocontentsource/applepassthrough.md)
- [`AVAudioContentSource.passthrough`](avaudiocontentsource/passthrough.md)

### Using placeholder values

- [`AVAudioContentSource.reserved`](avaudiocontentsource/reserved.md)
- [`AVAudioContentSource.unspecified`](avaudiocontentsource/unspecified.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Managing packet dependencies

- [`audioSyncPacketFrequency`](avaudioconverter/audiosyncpacketfrequency.md)
- [`contentSource`](avaudioconverter/contentsource.md)
- [`dynamicRangeControlConfiguration`](avaudioconverter/dynamicrangecontrolconfiguration.md)
- [`AVAudioDynamicRangeControlConfiguration`](avaudiodynamicrangecontrolconfiguration.md)
