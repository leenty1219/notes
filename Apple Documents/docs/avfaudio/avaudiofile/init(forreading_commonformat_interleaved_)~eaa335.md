---
title: "init(forReading:commonFormat:interleaved:)"
path: /documentation/avfaudio/avaudiofile/init(forreading:commonformat:interleaved:)
url: https://developer.apple.com/documentation/avfaudio/avaudiofile/init(forreading:commonformat:interleaved:)
kind: init
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(forReading:commonFormat:interleaved:)

*Initializer*

Opens a file for reading using the specified processing format.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(forReading fileURL: URL, commonFormat format: AVAudioCommonFormat, interleaved: Bool) throws
```

## Parameters

- `fileURL`: The file to read.
- `format`: The processing format to use when reading from the file.
- `interleaved`: The Boolean value that indicates whether to use an interleaved processing format.

## Return Value

A new `AVAudioFile` instance you use for reading.

## Discussion

The processing format refers to the buffers it reads from the file. The system reads the content and converts from the file format to the processing format. The processing format must be at the same sample rate as the actual file contents, and must be linear PCM. The interleaved parameter determines whether the processing buffer is in an interleaved float format.

## See Also

### Creating an audio file

- [`init(forReading:)`](init(forreading_)~03d107.md) — Opens a file for reading using the standard, deinterleaved floating point format.
- [`init(forWriting:settings:)`](init(forwriting_settings_)~ea3786.md) — Opens a file for writing using the specified settings.
- [`init(forWriting:settings:commonFormat:interleaved:)`](init(forwriting_settings_commonformat_interleaved_)~615135.md) — Opens a file for writing using a specified processing format and settings.
- [`init()`](init().md) *(deprecated)*
