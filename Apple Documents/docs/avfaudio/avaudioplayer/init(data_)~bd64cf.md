---
title: "init(data:)"
path: /documentation/avfaudio/avaudioplayer/init(data:)
url: https://developer.apple.com/documentation/avfaudio/avaudioplayer/init(data:)
kind: init
module: AVFAudio
platforms: "iOS 2.2+, iPadOS 2.2+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# init(data:)

*Initializer*

Creates a player to play in-memory audio data.

**Availability:** iOS 2.2+, iPadOS 2.2+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
init(data: Data) throws
```

## Parameters

- `data`: A buffer with the audio data to play.

## Return Value

A new audio player instance, or [`nil`](../../objectivec/nil-227m0.md) if an error occurs.

## Discussion

The audio data must be in a format that Core Audio supports.

## See Also

### Creating an audio player

- [`init(contentsOf:)`](init(contentsof_)~d53f41.md) — Creates a player to play audio from a file.
- [`init(contentsOf:fileTypeHint:)`](init(contentsof_filetypehint_)~e1937f.md) — Creates a player to play audio from a file of a particular type.
- [`init(data:fileTypeHint:)`](init(data_filetypehint_)~a77770.md) — Creates a player to play in-memory audio data of a particular type.
