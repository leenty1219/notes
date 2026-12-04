---
title: "AVExperienceController.ExpandedConfiguration.Placement"
path: /documentation/avkit/avexperiencecontroller/expandedconfiguration/placement
url: https://developer.apple.com/documentation/avkit/avexperiencecontroller/expandedconfiguration/placement
kind: struct
module: AVKit
platforms: "visionOS 2.0+"
---

# AVExperienceController.ExpandedConfiguration.Placement

*Structure*

A structure that represents where the video will be experienced.

**Availability:** visionOS 2.0+

```swift
struct Placement
```

## Overview

Control where an experience is placed. It can be over a UIScene.

## Topics

### Placements

- [`over(scene:)`](placement/over(scene_)~23ddf8.md) — Places the video over the provided scene.
- [`unspecified`](placement/unspecified.md) — Doesn’t specify placement.

## Relationships

### Conforms To

- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Specifying placement

- [`fallbackPlacement`](fallbackplacement.md) — A fallback placement to use when the original container isn’t in the view controller hierarchy.
