---
title: "deliversPreviewSizedOutputBuffers"
path: /documentation/avfoundation/avcapturevideodataoutput/deliverspreviewsizedoutputbuffers
url: https://developer.apple.com/documentation/avfoundation/avcapturevideodataoutput/deliverspreviewsizedoutputbuffers
kind: property
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# deliversPreviewSizedOutputBuffers

*Instance Property*

A Boolean value that indicates whether the output is configured to deliver preview-sized buffers.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var deliversPreviewSizedOutputBuffers: Bool { get set }
```

## Discussion

[`AVCaptureVideoDataOutput`](../avcapturevideodataoutput.md) produces preview-sized buffers, which are approximately the size of the screen, when its [`automaticallyConfiguresOutputBufferDimensions`](automaticallyconfiguresoutputbufferdimensions.md) property is [`true`](../../swift/true.md). If you wish to manually set this property, you must first set [`automaticallyConfiguresOutputBufferDimensions`](automaticallyconfiguresoutputbufferdimensions.md) to [`false`](../../swift/false.md).

## See Also

### Configuring video capture

- [`videoSettings`](videosettings.md) — A dictionary that contains the compression settings for the output.
- [Video settings](../video-settings.md) — Configure video processing settings using standard key and value constants.
- [`alwaysDiscardsLateVideoFrames`](alwaysdiscardslatevideoframes.md) — Indicates whether to drop video frames if they arrive late.
- [`automaticallyConfiguresOutputBufferDimensions`](automaticallyconfiguresoutputbufferdimensions.md) — A Boolean value that indicates whether the output automatically configures the size of output buffers.
- [`preparesCellularRadioForNetworkConnection`](preparescellularradiofornetworkconnection.md) — Indicates whether the receiver should prepare the cellular radio for imminent network activity.
- [`preservesDynamicHDRMetadata`](preservesdynamichdrmetadata.md) — Indicates whether the receiver should preserve dynamic HDR metadata as an attachment on the output sample buffer’s underlying pixel buffer.
- [`recommendedMediaTimeScaleForAssetWriter`](recommendedmediatimescaleforassetwriter.md) — Indicates the recommended media timescale for the video track.
- [`recommendedMovieMetadata(forVideoCodecType:assetWriterOutputFileType:)`](recommendedmoviemetadata(forvideocodectype_assetwriteroutputfiletype_)~1800e9.md) — Recommends movie-level metadata for a particular video codec type and output file type, to be used with an asset writer input.
- [`recommendedVideoSettings(forVideoCodecType:assetWriterOutputFileType:)`](recommendedvideosettings(forvideocodectype_assetwriteroutputfiletype_)~9ad385.md) — Returns a video settings dictionary appropriate for capturing video to a file with the specified codec and type.
- [`recommendedVideoSettings(forVideoCodecType:assetWriterOutputFileType:outputFileURL:)`](recommendedvideosettings(forvideocodectype_assetwriteroutputfiletype_outputfileurl_)~110fb2.md) — Returns a dictionary of recommended output settings for writing the specified code, file type, and output URL.
- [`recommendedVideoSettingsForAssetWriter(writingTo:)`](recommendedvideosettingsforassetwriter(writingto_)~e25dc3.md) — Specifies the recommended settings for use with an AVAssetWriterInput.
