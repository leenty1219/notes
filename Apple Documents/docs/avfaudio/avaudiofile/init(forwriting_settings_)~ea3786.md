---
title: "init(forWriting:settings:)"
path: /documentation/avfaudio/avaudiofile/init(forwriting:settings:)
url: https://developer.apple.com/documentation/avfaudio/avaudiofile/init(forwriting:settings:)
kind: init
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(forWriting:settings:)

*Initializer*

Opens a file for writing using the specified settings.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(forWriting fileURL: URL, settings: [String : Any]) throws
```

## Parameters

- `fileURL`: The path of the file to create for writing.
- `settings`: The format of the file to create.

## Return Value

A new `AVAudioFile` instance for writing.

## Discussion

This method infers the file type to create from the file extension of `fileURL`, and overwrites a file at the specified URL if a file exists.

The file opens for writing using the standard format [`AVAudioCommonFormat.pcmFormatFloat32`](../avaudiocommonformat/pcmformatfloat32.md). For more information about the `settings` parameter, see the [`settings`](../avaudiorecorder/settings.md) property in the [`AVAudioRecorder`](../avaudiorecorder.md) class.

## See Also

### Related Documentation

- [`url`](url.md) — The location of the audio file.

### Creating an audio file

- [`init(forReading:)`](init(forreading_)~03d107.md) — Opens a file for reading using the standard, deinterleaved floating point format.
- [`init(forReading:commonFormat:interleaved:)`](init(forreading_commonformat_interleaved_)~eaa335.md) — Opens a file for reading using the specified processing format.
- [`init(forWriting:settings:commonFormat:interleaved:)`](init(forwriting_settings_commonformat_interleaved_)~615135.md) — Opens a file for writing using a specified processing format and settings.
- [`init()`](init().md) *(deprecated)*
