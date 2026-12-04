---
title: "init(from:to:)"
path: /documentation/avfaudio/avaudioconverter/init(from:to:)
url: https://developer.apple.com/documentation/avfaudio/avaudioconverter/init(from:to:)
kind: init
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(from:to:)

*Initializer*

Creates an audio converter object from the specified input and output formats.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init?(from fromFormat: AVAudioFormat, to toFormat: AVAudioFormat)
```

## Parameters

- `fromFormat`: The input audio format.
- `toFormat`: The audio format to convert to.

## Return Value

An [`AVAudioConverter`](../avaudioconverter.md) instance, or `nil` if the format conversion isn’t possible.
