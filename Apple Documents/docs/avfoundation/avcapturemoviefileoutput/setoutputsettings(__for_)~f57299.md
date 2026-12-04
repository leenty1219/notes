---
title: "setOutputSettings(_:for:)"
path: /documentation/avfoundation/avcapturemoviefileoutput/setoutputsettings(_:for:)
url: https://developer.apple.com/documentation/avfoundation/avcapturemoviefileoutput/setoutputsettings(_:for:)
kind: method
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# setOutputSettings(_:for:)

*Instance Method*

Sets the options the output uses to encode media from the given connection while recording.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
func setOutputSettings(_ outputSettings: [String : Any]?, for connection: AVCaptureConnection)
```

## Parameters

- `outputSettings`: A dictionary of output settings. Pass an empty dictionary to specify that the format of the media from the connection shouldn’t change before writing to the file. Pass `nil` to specify that the session preset determines output format.
- `connection`: The connection delivering the media to encode.

## Discussion

For details on output settings, see [Video settings](../video-settings.md) for video connections and [Audio settings](../audio-settings.md) for audio connections.

On iOS, your output settings dictionary may only contain keys listed returned from the [`supportedOutputSettingsKeys(for:)`](supportedoutputsettingskeys(for_)~0d9092.md) method. If you specify any other key, the system throws an invalid argument exception. Additionally, the value you specify for [`AVVideoCodecKey`](../avvideocodeckey.md) should be present in the [`availableVideoCodecTypes`](availablevideocodectypes.md) array. If you specify [`AVVideoCompressionPropertiesKey`](../avvideocompressionpropertieskey.md), you must also specify a valid value for [`AVVideoCodecKey`](../avvideocodeckey.md).

On iOS, the [`outputSettings(for:)`](outputsettings(for_)~3db512.md) method always provides a fully populated dictionary. If you call [`outputSettings(for:)`](outputsettings(for_)~3db512.md) with the intent of overriding a few of the values, you must exclude keys that aren’t supported before calling [`setOutputSettings(_:for:)`](setoutputsettings(__for_)~f57299.md). When providing an [`AVVideoCompressionPropertiesKey`](../avvideocompressionpropertieskey.md) sub dictionary, you may specify a sparse dictionary. A movie file output object always fills in missing keys with default values for the current capture session configuration.

## See Also

### Managing output settings

- [`supportedOutputSettingsKeys(for:)`](supportedoutputsettingskeys(for_)~0d9092.md) — Returns a list of supported keys to use in the output settings dictionary.
- [`outputSettings(for:)`](outputsettings(for_)~3db512.md) — Returns the settings the output uses to encode media from the specified connection.
- [`availableVideoCodecTypes`](availablevideocodectypes.md) — The video codecs types the output supports for recording movie files.
