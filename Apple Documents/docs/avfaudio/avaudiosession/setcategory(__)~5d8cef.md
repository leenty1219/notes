---
title: "setCategory(_:)"
path: /documentation/avfaudio/avaudiosession/setcategory(_:)
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/setcategory(_:)
kind: method
module: AVFAudio
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# setCategory(_:)

*Instance Method*

Sets the audio session’s category.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func setCategory(_ category: AVAudioSession.Category) throws
```

## Parameters

- `category`: The category to apply to the audio session. See [`AVAudioSession.Category`](category-swift.struct.md) for supported category values.

## Discussion

The audio session’s category defines how the app uses audio. Typically, you set the category before activating the session. You can also set the category while the session is active, but this results in an immediate route change.

> **Note**
>
>  Instead of setting your [`category`](category-swift.property.md) and [`mode`](mode-swift.property.md) properties independently, set them at the same time using the [`setCategory(_:mode:options:)`](setcategory(__mode_options_)~3e7626.md) or [`setCategory(_:mode:policy:options:)`](setcategory(__mode_policy_options_)~959949.md) method.

## See Also

### Configuring standard audio behaviors

- [`setCategory(_:mode:policy:options:)`](setcategory(__mode_policy_options_)~959949.md) — Sets the session category, mode, route-sharing policy, and options.
- [`setCategory(_:mode:options:)`](setcategory(__mode_options_)~3e7626.md) — Sets the audio session’s category, mode, and options.
- [`setCategory(_:options:)`](setcategory(__options_)~efc42b.md) — Sets the audio session’s category with the specified options.
- [`setMode(_:)`](setmode(__)~41fd45.md) — Sets the audio session’s mode.
