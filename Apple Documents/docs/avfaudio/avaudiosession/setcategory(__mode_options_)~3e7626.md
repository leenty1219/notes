---
title: "setCategory(_:mode:options:)"
path: /documentation/avfaudio/avaudiosession/setcategory(_:mode:options:)
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/setcategory(_:mode:options:)
kind: method
module: AVFAudio
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# setCategory(_:mode:options:)

*Instance Method*

Sets the audio session’s category, mode, and options.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
func setCategory(_ category: AVAudioSession.Category, mode: AVAudioSession.Mode, options: AVAudioSession.CategoryOptions = []) throws
```

## Parameters

- `category`: The category to apply to the audio session. See [`AVAudioSession.Category`](category-swift.struct.md) for supported category values.
- `mode`: The audio session mode to apply to the audio session. For a list of values, see [`AVAudioSession.Mode`](mode-swift.struct.md).
- `options`: A mask of additional options for handling audio. For a list of constants, see [`AVAudioSession.CategoryOptions`](categoryoptions-swift.struct.md).

## Discussion

The audio session’s [`category`](category-swift.property.md) and [`mode`](mode-swift.property.md) together define how your app uses audio. Typically, you set the category and mode before activating the session. You can also set the category or mode while the session is active, but doing so results in an immediate change.

## See Also

### Configuring standard audio behaviors

- [`setCategory(_:mode:policy:options:)`](setcategory(__mode_policy_options_)~959949.md) — Sets the session category, mode, route-sharing policy, and options.
- [`setCategory(_:options:)`](setcategory(__options_)~efc42b.md) — Sets the audio session’s category with the specified options.
- [`setCategory(_:)`](setcategory(__)~5d8cef.md) — Sets the audio session’s category.
- [`setMode(_:)`](setmode(__)~41fd45.md) — Sets the audio session’s mode.
