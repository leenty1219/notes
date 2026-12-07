---
title: "init(contentsOf:)"
path: /documentation/avfaudio/avaudioplayer/init(contentsof:)
url: https://developer.apple.com/documentation/avfaudio/avaudioplayer/init(contentsof:)
kind: init
module: AVFAudio
platforms: "iOS 2.2+, iPadOS 2.2+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# init(contentsOf:)

*Initializer*

Creates a player to play audio from a file.

**Availability:** iOS 2.2+, iPadOS 2.2+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
init(contentsOf url: URL) throws
```

## Parameters

- `url`: A URL that identifies the local audio file to play.

## Return Value

A new audio player instance, or [`nil`](../../objectivec/nil-227m0.md) if an error occurs.

## Discussion

The audio data must be in a format that Core Audio supports.

## See Also

### Creating an audio player

- [`init(contentsOf:fileTypeHint:)`](init(contentsof_filetypehint_)~e1937f.md) — Creates a player to play audio from a file of a particular type.
- [`init(data:)`](init(data_)~bd64cf.md) — Creates a player to play in-memory audio data.
- [`init(data:fileTypeHint:)`](init(data_filetypehint_)~a77770.md) — Creates a player to play in-memory audio data of a particular type.
