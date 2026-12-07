---
title: "assetReaderVideoCompositionOutputWithVideoTracks:videoSettings:"
path: /documentation/avfoundation/avassetreadervideocompositionoutput/assetreadervideocompositionoutputwithvideotracks:videosettings:
url: https://developer.apple.com/documentation/avfoundation/avassetreadervideocompositionoutput/assetreadervideocompositionoutputwithvideotracks:videosettings:
kind: method
module: AVFoundation
platforms: "iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# assetReaderVideoCompositionOutputWithVideoTracks:videoSettings:

*Type Method*

Returns a new object that reads composited video from the specified video tracks.

**Availability:** iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```occ
+ (instancetype) assetReaderVideoCompositionOutputWithVideoTracks:(NSArray<AVAssetTrack *> *) videoTracks videoSettings:(NSDictionary<NSString *,id> *) videoSettings;
```

## Parameters

- `videoTracks`: An array of asset tracks from which the created object should read video frames for compositing. The media type of each track must be [`video`](../avmediatype/video.md).
- `videoSettings`: A dictionary of video settings to use for sample output, or `nil` if you want to receive decoded samples in a convenient uncompressed format, with properties determined according to the properties of the specified video tracks.

  You use keys from [`CVPixelBuffer`](../../corevideo/cvpixelbuffer.md), depending on the output format you want.

## Return Value

A new video composition output, or `nil` if initialization fails.

## See Also

### Creating a video composition output

- [`init(videoTracks:videoSettings:)`](init(videotracks_videosettings_)~7a67e9.md) — Creates an object that reads composited video frames from the specified video tracks.
