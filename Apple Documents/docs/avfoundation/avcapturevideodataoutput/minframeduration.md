---
title: "minFrameDuration"
path: /documentation/avfoundation/avcapturevideodataoutput/minframeduration
url: https://developer.apple.com/documentation/avfoundation/avcapturevideodataoutput/minframeduration
kind: property
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 5.0), iPadOS 4.0+ (deprecated 5.0), Mac Catalyst 14.0+ (deprecated 13.1)"
---

# minFrameDuration

*Instance Property*

The minimum frame duration.

**Availability:** iOS 4.0+ (deprecated 5.0), iPadOS 4.0+ (deprecated 5.0), Mac Catalyst 14.0+ (deprecated 13.1)

```occ
@property (nonatomic) CMTime minFrameDuration;
```

## Discussion

This property specifies the minimum duration of each video frame produced by the video data output, placing a lower bound on the amount of time that should separate consecutive frames. This is equivalent to the inverse of the maximum frame rate. A value of [`zero`](../../coremedia/cmtime/zero.md) or [`invalid`](../../coremedia/cmtime/invalid.md) indicates an unlimited maximum frame rate.

The default value is [`invalid`](../../coremedia/cmtime/invalid.md).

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
- [`recommendedVideoSettings(forVideoCodecType:assetWriterOutputFileType:outputFileURL:)`](recommendedvideosettings(forvideocodectype_assetwriteroutputfiletype_outputfileurl_)~110fb2.md) — Returns a dictionary of recommended output settings for writing the specified code, file type, and output URL.
- [`recommendedVideoSettingsForAssetWriter(writingTo:)`](recommendedvideosettingsforassetwriter(writingto_)~e25dc3.md) — Specifies the recommended settings for use with an AVAssetWriterInput.
