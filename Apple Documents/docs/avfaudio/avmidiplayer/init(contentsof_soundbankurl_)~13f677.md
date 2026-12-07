---
title: "init(contentsOf:soundBankURL:)"
path: /documentation/avfaudio/avmidiplayer/init(contentsof:soundbankurl:)
url: https://developer.apple.com/documentation/avfaudio/avmidiplayer/init(contentsof:soundbankurl:)
kind: init
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# init(contentsOf:soundBankURL:)

*Initializer*

Creates a player to play a MIDI file with the specified soundbank.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
init(contentsOf inURL: URL, soundBankURL bankURL: URL?) throws
```

## Parameters

- `inURL`: The URL of the file to play.
- `bankURL`: The URL of the sound bank. The sound bank must be in SoundFont2 or DLS format. In macOS, you can pass [`nil`](../../objectivec/nil-227m0.md) for the bank URL argument to use the default sound bank. In iOS, you must always pass a valid bank file.

## Return Value

A new MIDI player, or [`nil`](../../objectivec/nil-227m0.md) if an error occurred.

## See Also

### Creating a MIDI player

- [`init(data:soundBankURL:)`](init(data_soundbankurl_)~35c358.md) — Creates a player to play MIDI data with the specified soundbank.
