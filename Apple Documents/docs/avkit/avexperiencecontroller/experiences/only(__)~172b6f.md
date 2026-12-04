---
title: "only(_:)"
path: /documentation/avkit/avexperiencecontroller/experiences/only(_:)
url: https://developer.apple.com/documentation/avkit/avexperiencecontroller/experiences/only(_:)
kind: method
module: AVKit
platforms: "visionOS 2.0+"
---

# only(_:)

*Type Method*

Returns a set of experiences for the provided list.

**Availability:** visionOS 2.0+

```swift
static func only<C>(_ experiences: C) -> AVExperienceController.Experiences where C : Collection, C.Element == AVExperienceController.Experience
```

## Parameters

- `experiences`: The experiences to include. Order and duplication are not significant.

## Discussion

Use this method when the use case requires a specific set of experiences.

## See Also

### Defining experiences

- [`recommended(excluding:including:)`](recommended(excluding_including_)~7d066b.md) — Returns the recommended set of experiences.
