---
title: "availableVideoCodecTypes"
path: /documentation/avfoundation/avcapturemoviefileoutput/availablevideocodectypes
url: https://developer.apple.com/documentation/avfoundation/avcapturemoviefileoutput/availablevideocodectypes
kind: property
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# availableVideoCodecTypes

*Instance Property*

The video codecs types the output supports for recording movie files.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var availableVideoCodecTypes: [AVVideoCodecType] { get }
```

## Discussion

The first codec in this list is the default for recording movie files. To record using a different codec, call the [`setOutputSettings(_:for:)`](setoutputsettings(__for_)~f57299.md) method, passing a video settings dictionary with a value for [`AVVideoCodecKey`](../avvideocodeckey.md) that matches one of the other values in this list.

## See Also

### Managing output settings

- [`supportedOutputSettingsKeys(for:)`](supportedoutputsettingskeys(for_)~0d9092.md) — Returns a list of supported keys to use in the output settings dictionary.
- [`outputSettings(for:)`](outputsettings(for_)~3db512.md) — Returns the settings the output uses to encode media from the specified connection.
- [`setOutputSettings(_:for:)`](setoutputsettings(__for_)~f57299.md) — Sets the options the output uses to encode media from the given connection while recording.
