---
title: "setCategory(_:mode:policy:options:)"
path: /documentation/avfaudio/avaudiosession/setcategory(_:mode:policy:options:)
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/setcategory(_:mode:policy:options:)
kind: method
module: AVFAudio
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, tvOS 11.0+, visionOS 1.0+, watchOS 5.0+"
---

# setCategory(_:mode:policy:options:)

*Instance Method*

Sets the session category, mode, route-sharing policy, and options.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, tvOS 11.0+, visionOS 1.0+, watchOS 5.0+

```swift
func setCategory(_ category: AVAudioSession.Category, mode: AVAudioSession.Mode, policy: AVAudioSession.RouteSharingPolicy, options: AVAudioSession.CategoryOptions = []) throws
```

## Parameters

- `category`: The category to apply to the audio session. See [`AVAudioSession.Category`](category-swift.struct.md) for supported category values.
- `mode`: The audio session mode to apply to the audio session. For a list of values, see [`AVAudioSession.Mode`](mode-swift.struct.md).
- `policy`: The route-sharing policy to apply to the audio session. For a list of values, see [`AVAudioSession.RouteSharingPolicy`](routesharingpolicy-swift.enum.md).
- `options`: A mask of additional options for handling audio. For a list of constants, see [`AVAudioSession.CategoryOptions`](categoryoptions-swift.struct.md).

## Discussion

You specify options only with a default routing policy. With a long-form route-sharing policy, you can use the [`playback`](category-swift.struct/playback.md) category and the [`default`](mode-swift.struct/default.md), [`moviePlayback`](mode-swift.struct/movieplayback.md), and [`spokenAudio`](mode-swift.struct/spokenaudio.md) modes.

## See Also

### Configuring standard audio behaviors

- [`setCategory(_:mode:options:)`](setcategory(__mode_options_)~3e7626.md) — Sets the audio session’s category, mode, and options.
- [`setCategory(_:options:)`](setcategory(__options_)~efc42b.md) — Sets the audio session’s category with the specified options.
- [`setCategory(_:)`](setcategory(__)~5d8cef.md) — Sets the audio session’s category.
- [`setMode(_:)`](setmode(__)~41fd45.md) — Sets the audio session’s mode.
