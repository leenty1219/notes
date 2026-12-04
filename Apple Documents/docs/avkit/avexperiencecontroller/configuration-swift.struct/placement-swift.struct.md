---
title: "AVExperienceController.Configuration.Placement"
path: /documentation/avkit/avexperiencecontroller/configuration-swift.struct/placement-swift.struct
url: https://developer.apple.com/documentation/avkit/avexperiencecontroller/configuration-swift.struct/placement-swift.struct
kind: struct
module: AVKit
platforms: "visionOS 26.0+"
---

# AVExperienceController.Configuration.Placement

*Structure*

A struct used to set the placement for the media playback to be experienced.

**Availability:** visionOS 26.0+

```swift
struct Placement
```

## Overview

Controls where an experience is placed. It can be over a UIScene.

## Topics

### Placements

- [`over(scene:)`](placement-swift.struct/over(scene_)~23ddf8.md) — Place the video over the provided scene.
- [`unspecified`](placement-swift.struct/unspecified.md) — Used as default when no UIScene is specified as a placement.

## Relationships

### Conforms To

- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Configuring placement

- [`placement`](placement-swift.property.md) — Supply a Placement to be used when the original container isn’t added to the view controller hierarchy; i.e. the AVPlayerViewController is off-screen.
