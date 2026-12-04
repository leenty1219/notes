---
title: "unspecified"
path: /documentation/avkit/avexperiencecontroller/configuration-swift.struct/placement-swift.struct/unspecified
url: https://developer.apple.com/documentation/avkit/avexperiencecontroller/configuration-swift.struct/placement-swift.struct/unspecified
kind: property
module: AVKit
platforms: "visionOS 26.0+"
---

# unspecified

*Type Property*

Used as default when no UIScene is specified as a placement.

**Availability:** visionOS 26.0+

```swift
static var unspecified: AVExperienceController.Configuration.Placement { get }
```

## Discussion

Experiences will be placed over the UIScene of the original container. If contained within a UIScene, the system will use that scene as a placement, if possible.

## See Also

### Placements

- [`over(scene:)`](over(scene_)~23ddf8.md) — Place the video over the provided scene.
