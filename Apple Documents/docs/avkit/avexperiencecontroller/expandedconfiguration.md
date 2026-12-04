---
title: "AVExperienceController.ExpandedConfiguration"
path: /documentation/avkit/avexperiencecontroller/expandedconfiguration
url: https://developer.apple.com/documentation/avkit/avexperiencecontroller/expandedconfiguration
kind: struct
module: AVKit
platforms: "visionOS 2.0+"
---

# AVExperienceController.ExpandedConfiguration

*Structure*

A structure that specifies options for an expanded experience.

**Availability:** visionOS 2.0+

```swift
struct ExpandedConfiguration
```

## Overview

It’s valid to transition to this experience even when the original container isn’t in a view hierarchy. In this case, you must specify a [`fallbackPlacement`](expandedconfiguration/fallbackplacement.md) or the transition result is [`AVExperienceController.TransitionContext.TransitionResult.reversed(reason:)`](transitioncontext/transitionresult/reversed(reason_)~37b2fd.md).

## Topics

### Creating an expanded configuration

- [`init(fallbackPlacement:)`](expandedconfiguration/init(fallbackplacement_)~117385.md) — Creates a configuration object for an expanded experience.

### Specifying placement

- [`fallbackPlacement`](expandedconfiguration/fallbackplacement.md) — A fallback placement to use when the original container isn’t in the view controller hierarchy.
- [`AVExperienceController.ExpandedConfiguration.Placement`](expandedconfiguration/placement.md) — A structure that represents where the video will be experienced.

### Configuring automatic immersive transitions

- [`automaticTransitionToImmersive`](expandedconfiguration/automatictransitiontoimmersive-swift.property.md) — The expanded experience automatic transition behavior for the immersive experience.
- [`AVExperienceController.ExpandedConfiguration.AutomaticTransitionToImmersive`](expandedconfiguration/automatictransitiontoimmersive-swift.enum.md) — The expanded experience automatic transition behavior into the immersive experience.

## See Also

### Configuring experiences

- [`expanded`](configuration-swift.struct/expanded.md) — Configuration options for an expanded experience.
