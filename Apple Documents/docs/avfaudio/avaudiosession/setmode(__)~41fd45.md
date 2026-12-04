---
title: "setMode(_:)"
path: /documentation/avfaudio/avaudiosession/setmode(_:)
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/setmode(_:)
kind: method
module: AVFAudio
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# setMode(_:)

*Instance Method*

Sets the audio session’s mode.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func setMode(_ mode: AVAudioSession.Mode) throws
```

## Parameters

- `mode`: The audio session mode to apply to the audio session. See [`AVAudioSession.Mode`](mode-swift.struct.md) for supported mode values.

## Discussion

The audio session’s category and mode together define how your app uses audio. Typically, you set the category and mode before activating the session. You can also set the category or mode while the session is active, but doing so results in an immediate change.

> **Note**
>
>  Instead of setting your [`category`](category-swift.property.md) and [`mode`](mode-swift.property.md) properties independently, set them at the same time using the [`setCategory(_:mode:options:)`](setcategory(__mode_options_)~3e7626.md) or [`setCategory(_:mode:policy:options:)`](setcategory(__mode_policy_options_)~959949.md) method.

## See Also

### Configuring standard audio behaviors

- [`setCategory(_:mode:policy:options:)`](setcategory(__mode_policy_options_)~959949.md) — Sets the session category, mode, route-sharing policy, and options.
- [`setCategory(_:mode:options:)`](setcategory(__mode_options_)~3e7626.md) — Sets the audio session’s category, mode, and options.
- [`setCategory(_:options:)`](setcategory(__options_)~efc42b.md) — Sets the audio session’s category with the specified options.
- [`setCategory(_:)`](setcategory(__)~5d8cef.md) — Sets the audio session’s category.
