---
title: "init(forReading:)"
path: /documentation/avfaudio/avaudiofile/init(forreading:)
url: https://developer.apple.com/documentation/avfaudio/avaudiofile/init(forreading:)
kind: init
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(forReading:)

*Initializer*

Opens a file for reading using the standard, deinterleaved floating point format.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(forReading fileURL: URL) throws
```

## Parameters

- `fileURL`: The file to read.

## Return Value

A new `AVAudioFile` instance you use for reading.

## See Also

### Creating an audio file

- [`init(forReading:commonFormat:interleaved:)`](init(forreading_commonformat_interleaved_)~eaa335.md) — Opens a file for reading using the specified processing format.
- [`init(forWriting:settings:)`](init(forwriting_settings_)~ea3786.md) — Opens a file for writing using the specified settings.
- [`init(forWriting:settings:commonFormat:interleaved:)`](init(forwriting_settings_commonformat_interleaved_)~615135.md) — Opens a file for writing using a specified processing format and settings.
- [`init()`](init().md) *(deprecated)*
