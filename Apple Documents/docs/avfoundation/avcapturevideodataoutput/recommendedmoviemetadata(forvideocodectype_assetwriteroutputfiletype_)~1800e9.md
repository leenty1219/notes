---
title: "recommendedMovieMetadata(forVideoCodecType:assetWriterOutputFileType:)"
path: /documentation/avfoundation/avcapturevideodataoutput/recommendedmoviemetadata(forvideocodectype:assetwriteroutputfiletype:)
url: https://developer.apple.com/documentation/avfoundation/avcapturevideodataoutput/recommendedmoviemetadata(forvideocodectype:assetwriteroutputfiletype:)
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# recommendedMovieMetadata(forVideoCodecType:assetWriterOutputFileType:)

*Instance Method*

Recommends movie-level metadata for a particular video codec type and output file type, to be used with an asset writer input.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
func recommendedMovieMetadata(forVideoCodecType videoCodecType: AVVideoCodecType, assetWriterOutputFileType outputFileType: AVFileType) -> [AVMetadataItem]?
```

## Parameters

- `videoCodecType`: The desired [`AVVideoCodecKey`](../avvideocodeckey.md) to be used for compression (see [Video settings](../video-settings.md)).
- `outputFileType`: Specifies the UTI of the file type to be written (see [`AVFileType`](../avfiletype.md)).

## Return Value

A fully populated array of [`AVMetadataItem`](../avmetadataitem.md) objects compatible with [`AVAssetWriter`](../avassetwriter.md).

## Discussion

The value of this property is an array of [`AVMetadataItem`](../avmetadataitem.md) objects representing the collection of top-level metadata to be written in each output file. This array is suitable to use as the [`metadata`](../avassetwriter/metadata.md) property before you have called [`startWriting()`](../avassetwriter/startwriting().md). For more details see [`startWriting()`](../avassetwriter/startwriting().md).

The `videoCodecType` string you provide must be present in [`availableVideoCodecTypesForAssetWriter(writingTo:)`](availablevideocodectypesforassetwriter(writingto_)~6da736.md) array, or an `NSInvalidArgumentException` is thrown.

For clients writing files using a ProRes Raw codec type, white balance must be locked (call [`setWhiteBalanceModeLocked(with:completionHandler:)`](../avcapturedevice/setwhitebalancemodelocked(with_completionhandler_)~a5cbac.md)) before querying this property, or an `NSIvalidArgumentException` is thrown.

> **Note**
>
> The array of metadata is dependent on the current configuration of the receiver’s [`AVCaptureSession`](../avcapturesession.md) and its inputs. The array may change when the session’s configuration changes. As such, you should configure and start your session first, then query this method.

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
- [`recommendedVideoSettings(forVideoCodecType:assetWriterOutputFileType:)`](recommendedvideosettings(forvideocodectype_assetwriteroutputfiletype_)~9ad385.md) — Returns a video settings dictionary appropriate for capturing video to a file with the specified codec and type.
- [`recommendedVideoSettings(forVideoCodecType:assetWriterOutputFileType:outputFileURL:)`](recommendedvideosettings(forvideocodectype_assetwriteroutputfiletype_outputfileurl_)~110fb2.md) — Returns a dictionary of recommended output settings for writing the specified code, file type, and output URL.
- [`recommendedVideoSettingsForAssetWriter(writingTo:)`](recommendedvideosettingsforassetwriter(writingto_)~e25dc3.md) — Specifies the recommended settings for use with an AVAssetWriterInput.
