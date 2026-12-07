---
title: "setCategory(_:options:)"
path: /documentation/avfaudio/avaudiosession/setcategory(_:options:)
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/setcategory(_:options:)
kind: method
module: AVFAudio
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# setCategory(_:options:)

*Instance Method*

Sets the audio session’s category with the specified options.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func setCategory(_ category: AVAudioSession.Category, options: AVAudioSession.CategoryOptions = []) throws
```

## Parameters

- `category`: The category to apply to the audio session. See [`AVAudioSession.Category`](category-swift.struct.md) for supported category values.
- `options`: A mask of additional options for handling audio. For a list of constants, see [`AVAudioSession.CategoryOptions`](categoryoptions-swift.struct.md).

## Discussion

The audio session’s category defines how you intend to use audio in your app. Typically, you set the category before activating the session. You can also set the category while the session is active, but doing so results in an immediate route change.

You can tailor the behavior of certain categories by specifying a mask of category options. Specifying an unsupported option for the indicated category results in an error. See [`AVAudioSession.CategoryOptions`](categoryoptions-swift.struct.md) for category compatibility.

> **Note**
>
>  Instead of setting your [`category`](category-swift.property.md) and [`mode`](mode-swift.property.md) properties independently, set them at the same time using the [`setCategory(_:mode:options:)`](setcategory(__mode_options_)~3e7626.md) or [`setCategory(_:mode:policy:options:)`](setcategory(__mode_policy_options_)~959949.md) method.

## See Also

### Configuring standard audio behaviors

- [`setCategory(_:mode:policy:options:)`](setcategory(__mode_policy_options_)~959949.md) — Sets the session category, mode, route-sharing policy, and options.
- [`setCategory(_:mode:options:)`](setcategory(__mode_options_)~3e7626.md) — Sets the audio session’s category, mode, and options.
- [`setCategory(_:)`](setcategory(__)~5d8cef.md) — Sets the audio session’s category.
- [`setMode(_:)`](setmode(__)~41fd45.md) — Sets the audio session’s mode.
