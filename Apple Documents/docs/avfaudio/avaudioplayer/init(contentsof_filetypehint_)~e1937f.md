---
title: "init(contentsOf:fileTypeHint:)"
path: /documentation/avfaudio/avaudioplayer/init(contentsof:filetypehint:)
url: https://developer.apple.com/documentation/avfaudio/avaudioplayer/init(contentsof:filetypehint:)
kind: init
module: AVFAudio
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(contentsOf:fileTypeHint:)

*Initializer*

Creates a player to play audio from a file of a particular type.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(contentsOf url: URL, fileTypeHint utiString: String?) throws
```

## Parameters

- `url`: A URL that identifies the local audio file to play.
- `utiString`: The uniform type identifier (UTI) string of the file format.

## Return Value

A new audio player instance, or [`nil`](../../objectivec/nil-227m0.md) if there is an error.

## Discussion

The audio data must be in a format that Core Audio supports. Passing a file type hint helps the system parse the data if it can’t determine the file type or if the data is corrupt. See [`AVFileType`](../../avfoundation/avfiletype.md) for supported values.

## See Also

### Creating an audio player

- [`init(contentsOf:)`](init(contentsof_)~d53f41.md) — Creates a player to play audio from a file.
- [`init(data:)`](init(data_)~bd64cf.md) — Creates a player to play in-memory audio data.
- [`init(data:fileTypeHint:)`](init(data_filetypehint_)~a77770.md) — Creates a player to play in-memory audio data of a particular type.
