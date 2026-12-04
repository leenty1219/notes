---
title: "availableCategories"
path: /documentation/avfaudio/avaudiosession/availablecategories
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/availablecategories
kind: property
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# availableCategories

*Instance Property*

The audio session categories available on the current device.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var availableCategories: [AVAudioSession.Category] { get }
```

## Discussion

Not every device supports every audio session category. For instance, the [`record`](category-swift.struct/record.md) category isn’t available on a device that doesn’t support audio input.

Query this property to determine if the category you’d like to use is available on the current device.

## See Also

### Inspecting the category configuration

- [`category`](category-swift.property.md) — The current audio session category.
- [`AVAudioSession.Category`](category-swift.struct.md) — Audio session category identifiers.
- [`categoryOptions`](categoryoptions-swift.property.md) — The set of options associated with the current audio session category.
- [`AVAudioSession.CategoryOptions`](categoryoptions-swift.struct.md) — Constants that specify optional audio behaviors.
