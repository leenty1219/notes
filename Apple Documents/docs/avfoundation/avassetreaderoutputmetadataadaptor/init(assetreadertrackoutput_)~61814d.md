---
title: "init(assetReaderTrackOutput:)"
path: /documentation/avfoundation/avassetreaderoutputmetadataadaptor/init(assetreadertrackoutput:)
url: https://developer.apple.com/documentation/avfoundation/avassetreaderoutputmetadataadaptor/init(assetreadertrackoutput:)
kind: init
module: AVFoundation
platforms: "iOS 8.0+ (deprecated 27.0), iPadOS 8.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.10+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# init(assetReaderTrackOutput:)

*Initializer*

Creates an object that reads timed metadata groups from an asset reader output.

**Availability:** iOS 8.0+ (deprecated 27.0), iPadOS 8.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.10+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
init(assetReaderTrackOutput trackOutput: AVAssetReaderTrackOutput)
```

## Parameters

- `trackOutput`: A track output that vends sample buffers that contain metadata.

## Discussion

You can only create an adaptor with a track output that vends metadata, and that isn’t associated with another adaptor instance. Likewise, you can only create an adaptor with a track output whose asset reader hasn’t started reading.

> **Important**
>
>  Don’t call the [`copyNextSampleBuffer()`](../avassetreaderoutput/copynextsamplebuffer().md) method on the track output after you use it to initialize a timed metadata adaptor. Calling the track output’s [`copyNextSampleBuffer()`](../avassetreaderoutput/copynextsamplebuffer().md) method after this occurs results in the system throwing an exception.
