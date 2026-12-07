---
title: "categoryOptions"
path: /documentation/avfaudio/avaudiosession/categoryoptions-swift.property
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/categoryoptions-swift.property
kind: property
module: AVFAudio
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# categoryOptions

*Instance Property*

The set of options associated with the current audio session category.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var categoryOptions: AVAudioSession.CategoryOptions { get }
```

## Discussion

You use category options to tailor the behavior of the active audio session category. See [`AVAudioSession.CategoryOptions`](categoryoptions-swift.struct.md) for the supported values.

## See Also

### Inspecting the category configuration

- [`category`](category-swift.property.md) — The current audio session category.
- [`availableCategories`](availablecategories.md) — The audio session categories available on the current device.
- [`AVAudioSession.Category`](category-swift.struct.md) — Audio session category identifiers.
- [`AVAudioSession.CategoryOptions`](categoryoptions-swift.struct.md) — Constants that specify optional audio behaviors.
