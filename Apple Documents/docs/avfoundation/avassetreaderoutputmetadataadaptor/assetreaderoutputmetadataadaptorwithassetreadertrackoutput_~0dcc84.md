---
title: "assetReaderOutputMetadataAdaptorWithAssetReaderTrackOutput:"
path: /documentation/avfoundation/avassetreaderoutputmetadataadaptor/assetreaderoutputmetadataadaptorwithassetreadertrackoutput:
url: https://developer.apple.com/documentation/avfoundation/avassetreaderoutputmetadataadaptor/assetreaderoutputmetadataadaptorwithassetreadertrackoutput:
kind: method
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# assetReaderOutputMetadataAdaptorWithAssetReaderTrackOutput:

*Type Method*

Returns a new object that reads timed metadata groups from an asset reader output.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```occ
+ (instancetype) assetReaderOutputMetadataAdaptorWithAssetReaderTrackOutput:(AVAssetReaderTrackOutput *) trackOutput;
```

## Parameters

- `trackOutput`: A track output that vends sample buffers that contain metadata.

## Return Value

A metadata adaptor object.

## Discussion

You can only create an adaptor with a track output that vends metadata and isn’t associated with another adaptor instance. Likewise, you can only create an adaptor with a track output whose asset reader hasn’t started reading.

> **Important**
>
>  Don’t call the [`copyNextSampleBuffer()`](../avassetreaderoutput/copynextsamplebuffer().md) method on the track output after you use it to initialize a timed metadata adaptor. Calling the track output’s [`copyNextSampleBuffer()`](../avassetreaderoutput/copynextsamplebuffer().md) method after this occurs results in the system throwing an exception.

## See Also

### Creating a metadata adaptor

- [`init(assetReaderTrackOutput:)`](init(assetreadertrackoutput_)~61814d.md) — Creates an object that reads timed metadata groups from an asset reader output. *(deprecated)*
