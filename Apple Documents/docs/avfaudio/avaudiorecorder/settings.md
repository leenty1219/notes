---
title: "settings"
path: /documentation/avfaudio/avaudiorecorder/settings
url: https://developer.apple.com/documentation/avfaudio/avaudiorecorder/settings
kind: property
module: AVFAudio
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+, watchOS 4.0+"
---

# settings

*Instance Property*

The settings that describe the format of the recorded audio.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+, watchOS 4.0+

```swift
var settings: [String : Any] { get }
```

## Discussion

See [`init(url:settings:)`](init(url_settings_)-5whyq~81cfa2.md) for supported keys and values.

## See Also

### Inspecting the audio data

- [`url`](url.md) — The URL to which the recorder writes its data.
- [`format`](format.md) — The format of the recorded audio.
