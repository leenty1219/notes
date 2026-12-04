---
title: "load(from:options:)"
path: /documentation/avfaudio/avaudiosequencer/load(from:options:)-8o58w
url: https://developer.apple.com/documentation/avfaudio/avaudiosequencer/load(from:options:)-8o58w
kind: method
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+"
---

# load(from:options:)

*Instance Method*

Parses the data and adds its events to the sequence.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+

```swift
func load(from data: Data, options: AVMusicSequenceLoadOptions = []) throws
```

## Parameters

- `data`: The data to load from.
- `options`: Determines how the contents map to the tracks inside the sequence.

## See Also

### Managing sequence load options

- [`load(from:options:)`](load(from_options_)-9kb6m~572d16.md) — Loads the file the URL references and adds the events to the sequence.
- [`AVMusicSequenceLoadOptions`](../avmusicsequenceloadoptions.md) — A structure that defines whether data on different MIDI channels map to multiple tracks, or whether the framework preserves the tracks as they are.
