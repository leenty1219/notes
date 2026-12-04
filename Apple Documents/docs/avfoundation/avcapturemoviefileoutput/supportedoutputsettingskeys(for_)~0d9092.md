---
title: "supportedOutputSettingsKeys(for:)"
path: /documentation/avfoundation/avcapturemoviefileoutput/supportedoutputsettingskeys(for:)
url: https://developer.apple.com/documentation/avfoundation/avcapturemoviefileoutput/supportedoutputsettingskeys(for:)
kind: method
module: AVFoundation
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# supportedOutputSettingsKeys(for:)

*Instance Method*

Returns a list of supported keys to use in the output settings dictionary.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
func supportedOutputSettingsKeys(for connection: AVCaptureConnection) -> [String]
```

## Parameters

- `connection`: The connection that delivers the media to encode.

## Return Value

An array of keys that can be set in the [`setOutputSettings(_:for:)`](setoutputsettings(__for_)~f57299.md)method.

## See Also

### Managing output settings

- [`outputSettings(for:)`](outputsettings(for_)~3db512.md) — Returns the settings the output uses to encode media from the specified connection.
- [`setOutputSettings(_:for:)`](setoutputsettings(__for_)~f57299.md) — Sets the options the output uses to encode media from the given connection while recording.
- [`availableVideoCodecTypes`](availablevideocodectypes.md) — The video codecs types the output supports for recording movie files.
