---
title: "fallbackPlacement"
path: /documentation/avkit/avexperiencecontroller/expandedconfiguration/fallbackplacement
url: https://developer.apple.com/documentation/avkit/avexperiencecontroller/expandedconfiguration/fallbackplacement
kind: property
module: AVKit
platforms: "visionOS 2.0+"
---

# fallbackPlacement

*Instance Property*

A fallback placement to use when the original container isn’t in the view controller hierarchy.

**Availability:** visionOS 2.0+

```swift
var fallbackPlacement: AVExperienceController.ExpandedConfiguration.Placement
```

## Discussion

The system places the expanded experience over the scene of the original container. When the container isn’t available, the system uses this value. A transition to an expanded experience fails unless the container or this value specifies a valid placement.

## See Also

### Specifying placement

- [`AVExperienceController.ExpandedConfiguration.Placement`](placement.md) — A structure that represents where the video will be experienced.
