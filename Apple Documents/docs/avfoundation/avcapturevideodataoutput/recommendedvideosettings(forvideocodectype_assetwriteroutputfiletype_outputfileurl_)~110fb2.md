---
title: "recommendedVideoSettings(forVideoCodecType:assetWriterOutputFileType:outputFileURL:)"
path: /documentation/avfoundation/avcapturevideodataoutput/recommendedvideosettings(forvideocodectype:assetwriteroutputfiletype:outputfileurl:)
url: https://developer.apple.com/documentation/avfoundation/avcapturevideodataoutput/recommendedvideosettings(forvideocodectype:assetwriteroutputfiletype:outputfileurl:)
kind: method
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+"
---

# recommendedVideoSettings(forVideoCodecType:assetWriterOutputFileType:outputFileURL:)

*Instance Method*

Returns a dictionary of recommended output settings for writing the specified code, file type, and output URL.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+

```swift
func recommendedVideoSettings(forVideoCodecType videoCodecType: AVVideoCodecType, assetWriterOutputFileType outputFileType: AVFileType, outputFileURL: URL?) -> [String : Any]?
```

## Parameters

- `videoCodecType`: The type of video codec to use.
- `outputFileType`: The type of output file to write.
- `outputFileURL`: The URL of the output file to write.

## Return Value

A fully populated output settings dictionary suitable for configuring an asset writer input.

## See Also

### Configuring video capture

- [`videoSettings`](videosettings.md) — A dictionary that contains the compression settings for the output.
- [Video settings](../video-settings.md) — Configure video processing settings using standard key and value constants.
- [`alwaysDiscardsLateVideoFrames`](alwaysdiscardslatevideoframes.md) — Indicates whether to drop video frames if they arrive late.
- [`automaticallyConfiguresOutputBufferDimensions`](automaticallyconfiguresoutputbufferdimensions.md) — A Boolean value that indicates whether the output automatically configures the size of output buffers.
- [`deliversPreviewSizedOutputBuffers`](deliverspreviewsizedoutputbuffers.md) — A Boolean value that indicates whether the output is configured to deliver preview-sized buffers.
- [`preparesCellularRadioForNetworkConnection`](preparescellularradiofornetworkconnection.md) — Indicates whether the receiver should prepare the cellular radio for imminent network activity.
- [`preservesDynamicHDRMetadata`](preservesdynamichdrmetadata.md) — Indicates whether the receiver should preserve dynamic HDR metadata as an attachment on the output sample buffer’s underlying pixel buffer.
- [`recommendedMediaTimeScaleForAssetWriter`](recommendedmediatimescaleforassetwriter.md) — Indicates the recommended media timescale for the video track.
- [`recommendedMovieMetadata(forVideoCodecType:assetWriterOutputFileType:)`](recommendedmoviemetadata(forvideocodectype_assetwriteroutputfiletype_)~1800e9.md) — Recommends movie-level metadata for a particular video codec type and output file type, to be used with an asset writer input.
- [`recommendedVideoSettings(forVideoCodecType:assetWriterOutputFileType:)`](recommendedvideosettings(forvideocodectype_assetwriteroutputfiletype_)~9ad385.md) — Returns a video settings dictionary appropriate for capturing video to a file with the specified codec and type.
- [`recommendedVideoSettingsForAssetWriter(writingTo:)`](recommendedvideosettingsforassetwriter(writingto_)~e25dc3.md) — Specifies the recommended settings for use with an AVAssetWriterInput.
