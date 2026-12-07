---
title: "AVOutputSettingsPreset"
path: /documentation/avfoundation/avoutputsettingspreset
url: https://developer.apple.com/documentation/avfoundation/avoutputsettingspreset
kind: struct
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVOutputSettingsPreset

*Structure*

A structure that defines preset configurations for an output settings assistant.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct AVOutputSettingsPreset
```

## Topics

### Presets

- [`preset640x480`](avoutputsettingspreset/preset640x480.md) — A preset for H.264 video at 640 by 480 pixels.
- [`preset960x540`](avoutputsettingspreset/preset960x540.md) — A preset for H.264 video at 960 by 540 pixels.
- [`preset1280x720`](avoutputsettingspreset/preset1280x720.md) — A preset for H.264 video at 1280 by 720 pixels.
- [`preset1920x1080`](avoutputsettingspreset/preset1920x1080.md) — A preset for H.264 video at 1920 by 1080 pixels.
- [`preset3840x2160`](avoutputsettingspreset/preset3840x2160.md) — A preset for H.264 video at 3840 by 2160 pixels.
- [`hevc1920x1080WithAlpha`](avoutputsettingspreset/hevc1920x1080withalpha.md) — A preset for HEVC with Alpha video at 1920 by 1080 pixels.
- [`hevc1920x1080`](avoutputsettingspreset/hevc1920x1080.md) — A preset for HEVC video at 1920 by 1080 pixels.
- [`hevc3840x2160WithAlpha`](avoutputsettingspreset/hevc3840x2160withalpha.md) — A preset for HEVC with Alpha video at 3840 by 2160 pixels.
- [`hevc3840x2160`](avoutputsettingspreset/hevc3840x2160.md) — A preset for HEVC video at 3840 by 2160 pixels.
- [`hevc4320x2160`](avoutputsettingspreset/hevc4320x2160.md)
- [`hevc7680x4320`](avoutputsettingspreset/hevc7680x4320.md) — A preset for HEVC video at 7680 by 4320 pixels.
- [`mvhevc1440x1440`](avoutputsettingspreset/mvhevc1440x1440.md) — A preset for MV-HEVC video at 1440 by 1440 pixels.
- [`mvhevc4320x4320`](avoutputsettingspreset/mvhevc4320x4320.md)
- [`mvhevc7680x7680`](avoutputsettingspreset/mvhevc7680x7680.md)
- [`mvhevc960x960`](avoutputsettingspreset/mvhevc960x960.md) — A preset for MV-HEVC video at 960 by 960 pixels.

### Initializers

- [`init(rawValue:)`](avoutputsettingspreset/init(rawvalue_)~856649.md) — Creates a preset with a string value.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating an assistant

- [`init(preset:)`](avoutputsettingsassistant/init(preset_)~b99d80.md) — Creates an output setting assistant with a preset configuration.
- [`availableOutputSettingsPresets()`](avoutputsettingsassistant/availableoutputsettingspresets().md) — Returns an array of preset values to use to initialize an output settings assistant.
