---
title: "preservesDynamicHDRMetadata"
path: /documentation/avfoundation/avcapturevideodataoutput/preservesdynamichdrmetadata
url: https://developer.apple.com/documentation/avfoundation/avcapturevideodataoutput/preservesdynamichdrmetadata
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# preservesDynamicHDRMetadata

*Instance Property*

Indicates whether the receiver should preserve dynamic HDR metadata as an attachment on the output sample buffer’s underlying pixel buffer.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
var preservesDynamicHDRMetadata: Bool { get set }
```

## Discussion

Set this property to `true` if you wish to use [`AVCaptureVideoDataOutput`](../avcapturevideodataoutput.md) with [`AVAssetWriter`](../avassetwriter.md) to record HDR movies. You must also set `kVTCompressionPropertyKey_PreserveDynamicHDRMetadata` to `true` in the compression settings you pass to your [`AVAssetWriterInput`](../avassetwriterinput.md). These compression settings are represented under the [`AVVideoCompressionPropertiesKey`](../avvideocompressionpropertieskey.md) sub-dictionary of your top-level AVVideoSettings (see [Video settings](../video-settings.md)). When you set this key to `true`, performance improves, as the encoder is able to skip HDR metadata calculation for every frame. The default value is `false`.

## See Also

### Configuring video capture

- [`videoSettings`](videosettings.md) — A dictionary that contains the compression settings for the output.
- [Video settings](../video-settings.md) — Configure video processing settings using standard key and value constants.
- [`alwaysDiscardsLateVideoFrames`](alwaysdiscardslatevideoframes.md) — Indicates whether to drop video frames if they arrive late.
- [`automaticallyConfiguresOutputBufferDimensions`](automaticallyconfiguresoutputbufferdimensions.md) — A Boolean value that indicates whether the output automatically configures the size of output buffers.
- [`deliversPreviewSizedOutputBuffers`](deliverspreviewsizedoutputbuffers.md) — A Boolean value that indicates whether the output is configured to deliver preview-sized buffers.
- [`preparesCellularRadioForNetworkConnection`](preparescellularradiofornetworkconnection.md) — Indicates whether the receiver should prepare the cellular radio for imminent network activity.
- [`recommendedMediaTimeScaleForAssetWriter`](recommendedmediatimescaleforassetwriter.md) — Indicates the recommended media timescale for the video track.
- [`recommendedMovieMetadata(forVideoCodecType:assetWriterOutputFileType:)`](recommendedmoviemetadata(forvideocodectype_assetwriteroutputfiletype_)~1800e9.md) — Recommends movie-level metadata for a particular video codec type and output file type, to be used with an asset writer input.
- [`recommendedVideoSettings(forVideoCodecType:assetWriterOutputFileType:)`](recommendedvideosettings(forvideocodectype_assetwriteroutputfiletype_)~9ad385.md) — Returns a video settings dictionary appropriate for capturing video to a file with the specified codec and type.
- [`recommendedVideoSettings(forVideoCodecType:assetWriterOutputFileType:outputFileURL:)`](recommendedvideosettings(forvideocodectype_assetwriteroutputfiletype_outputfileurl_)~110fb2.md) — Returns a dictionary of recommended output settings for writing the specified code, file type, and output URL.
- [`recommendedVideoSettingsForAssetWriter(writingTo:)`](recommendedvideosettingsforassetwriter(writingto_)~e25dc3.md) — Specifies the recommended settings for use with an AVAssetWriterInput.
