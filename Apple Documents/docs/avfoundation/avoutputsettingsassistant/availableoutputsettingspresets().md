---
title: "availableOutputSettingsPresets()"
path: /documentation/avfoundation/avoutputsettingsassistant/availableoutputsettingspresets()
url: https://developer.apple.com/documentation/avfoundation/avoutputsettingsassistant/availableoutputsettingspresets()
kind: method
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# availableOutputSettingsPresets()

*Type Method*

Returns an array of preset values to use to initialize an output settings assistant.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
class func availableOutputSettingsPresets() -> [AVOutputSettingsPreset]
```

## Return Value

An array of available output settings presets.

## See Also

### Creating an assistant

- [`init(preset:)`](init(preset_)~b99d80.md) — Creates an output setting assistant with a preset configuration.
- [`AVOutputSettingsPreset`](../avoutputsettingspreset.md) — A structure that defines preset configurations for an output settings assistant.
