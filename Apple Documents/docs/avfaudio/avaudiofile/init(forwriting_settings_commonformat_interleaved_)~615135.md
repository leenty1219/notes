---
title: "init(forWriting:settings:commonFormat:interleaved:)"
path: /documentation/avfaudio/avaudiofile/init(forwriting:settings:commonformat:interleaved:)
url: https://developer.apple.com/documentation/avfaudio/avaudiofile/init(forwriting:settings:commonformat:interleaved:)
kind: init
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(forWriting:settings:commonFormat:interleaved:)

*Initializer*

Opens a file for writing using a specified processing format and settings.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(forWriting fileURL: URL, settings: [String : Any], commonFormat format: AVAudioCommonFormat, interleaved: Bool) throws
```

## Parameters

- `fileURL`: The path at which to create the file.
- `settings`: The format of the file to create.
- `format`: The processing format to use when writing to the file.
- `interleaved`: The Boolean value that indicates whether to use an interleaved processing format.

## Return Value

A new `AVAudioFile` instance for writing.

## Discussion

This method infers the file type to create from the file extension of `fileURL`, and overwrites a file at the specified URL if a file exists.

For more information about the `settings` parameter, see the [`settings`](../avaudiorecorder/settings.md) property in the [`AVAudioRecorder`](../avaudiorecorder.md) class.

## See Also

### Related Documentation

- [`url`](url.md) — The location of the audio file.
- [`processingFormat`](processingformat.md) — The processing format of the file.

### Creating an audio file

- [`init(forReading:)`](init(forreading_)~03d107.md) — Opens a file for reading using the standard, deinterleaved floating point format.
- [`init(forReading:commonFormat:interleaved:)`](init(forreading_commonformat_interleaved_)~eaa335.md) — Opens a file for reading using the specified processing format.
- [`init(forWriting:settings:)`](init(forwriting_settings_)~ea3786.md) — Opens a file for writing using the specified settings.
- [`init()`](init().md) *(deprecated)*
