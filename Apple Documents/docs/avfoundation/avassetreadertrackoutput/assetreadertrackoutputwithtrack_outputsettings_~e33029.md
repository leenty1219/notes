---
title: "assetReaderTrackOutputWithTrack:outputSettings:"
path: /documentation/avfoundation/avassetreadertrackoutput/assetreadertrackoutputwithtrack:outputsettings:
url: https://developer.apple.com/documentation/avfoundation/avassetreadertrackoutput/assetreadertrackoutputwithtrack:outputsettings:
kind: method
module: AVFoundation
platforms: "iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# assetReaderTrackOutputWithTrack:outputSettings:

*Type Method*

Returns a new object that reads media data from an asset track.

**Availability:** iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```occ
+ (instancetype) assetReaderTrackOutputWithTrack:(AVAssetTrack *) track outputSettings:(NSDictionary<NSString *,id> *) outputSettings;
```

## Parameters

- `track`: The track from which to read media samples.
- `outputSettings`: A dictionary of settings to use for sample output. Specify `nil` to receive samples in their storage format.

  You use keys and values from [Audio settings](../audio-settings.md), [Video settings](../video-settings.md), or [`CVPixelBuffer`](../../corevideo/cvpixelbuffer.md), depending on the media type and the output format you require.

## Return Value

A new asset reader, or `nil` if initialization fails.

## See Also

### Creating a track output

- [`init(track:outputSettings:)`](init(track_outputsettings_)~c581e6.md) — Creates an object that reads media data from an asset track.
- [Video settings](../video-settings.md) — Configure video processing settings using standard key and value constants.
