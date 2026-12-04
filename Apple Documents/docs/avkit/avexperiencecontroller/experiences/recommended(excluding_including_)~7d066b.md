---
title: "recommended(excluding:including:)"
path: /documentation/avkit/avexperiencecontroller/experiences/recommended(excluding:including:)
url: https://developer.apple.com/documentation/avkit/avexperiencecontroller/experiences/recommended(excluding:including:)
kind: method
module: AVKit
platforms: "visionOS 2.0+"
---

# recommended(excluding:including:)

*Type Method*

Returns the recommended set of experiences.

**Availability:** visionOS 2.0+

```swift
static func recommended<C>(excluding: C = [], including: C = []) -> AVExperienceController.Experiences where C : Collection, C.Element == AVExperienceController.Experience
```

## Parameters

- `excluding`: The experiences to remove. Removal happens before adding.
- `including`: The experiences to add. Redundant items are ignored.

## Discussion

Use this method to return the default recommended set of experiences for each platform and SDK version. Include or exclude experiences specifically desired or not supported by your app.

## See Also

### Defining experiences

- [`only(_:)`](only(__)~172b6f.md) — Returns a set of experiences for the provided list.
