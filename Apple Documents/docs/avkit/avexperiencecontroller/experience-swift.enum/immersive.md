---
title: "AVExperienceController.Experience.immersive"
path: /documentation/avkit/avexperiencecontroller/experience-swift.enum/immersive
url: https://developer.apple.com/documentation/avkit/avexperiencecontroller/experience-swift.enum/immersive
kind: case
module: AVKit
platforms: "visionOS 26.0+"
---

# AVExperienceController.Experience.immersive

*Case*

Indicates an experience in which the video extends beyond the app window boundaries/container.

**Availability:** visionOS 26.0+

```swift
case immersive
```

## Discussion

It is valid to transition to `immersive` even when the `AVPlayerViewController` is not in the view hiearchy. In this case, a Placement must be specified through the Configuration object. If no placement is specified, the transition result will be `.reversed`.

## See Also

### Supported experiences

- [`AVExperienceController.Experience.embedded`](embedded.md) — An experience where the video embeds within its original container.
- [`AVExperienceController.Experience.expanded`](expanded.md) — An experience where the system places the video outside of its original container.
- [`AVExperienceController.Experience.multiview`](multiview.md) — An experience where multiple videos play together.
