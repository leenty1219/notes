---
title: "outputSettings(for:)"
path: /documentation/avfoundation/avcapturemoviefileoutput/outputsettings(for:)
url: https://developer.apple.com/documentation/avfoundation/avcapturemoviefileoutput/outputsettings(for:)
kind: method
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# outputSettings(for:)

*Instance Method*

Returns the settings the output uses to encode media from the specified connection.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
func outputSettings(for connection: AVCaptureConnection) -> [String : Any]
```

## Parameters

- `connection`: The connection delivering the media to encode.

## Return Value

A dictionary of output settings.

## Discussion

If the returned value is an empty dictionary, the format of the media from the connection isn’t changed before writing to the file.

If you call [`setOutputSettings(_:for:)`](setoutputsettings(__for_)~f57299.md) with a `nil` dictionary, this method returns a non-`nil` dictionary that reflects the settings used by the capture session’s [`sessionPreset`](../avcapturesession/sessionpreset.md) value.

## See Also

### Managing output settings

- [`supportedOutputSettingsKeys(for:)`](supportedoutputsettingskeys(for_)~0d9092.md) — Returns a list of supported keys to use in the output settings dictionary.
- [`setOutputSettings(_:for:)`](setoutputsettings(__for_)~f57299.md) — Sets the options the output uses to encode media from the given connection while recording.
- [`availableVideoCodecTypes`](availablevideocodectypes.md) — The video codecs types the output supports for recording movie files.
