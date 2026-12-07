---
title: "experience"
path: /documentation/avkit/avexperiencecontroller/experience-swift.property
url: https://developer.apple.com/documentation/avkit/avexperiencecontroller/experience-swift.property
kind: property
module: AVKit
platforms: "visionOS 2.0+"
---

# experience

*Instance Property*

The current experience.

**Availability:** visionOS 2.0+

```swift
@MainActor final var experience: AVExperienceController.Experience { get }
```

## Discussion

The system updates this value only after the [`status`](transitioncontext/status-swift.property.md) changes to [`AVExperienceController.TransitionContext.Status.finished(result:)`](transitioncontext/status-swift.enum/finished(result_)~06977e.md).

Implement the [`experienceController(_:didChangeTransitionContext:)`](delegate-swift.protocol/experiencecontroller(__didchangetransitioncontext_)~3515a1.md) delegate method to observe changes to this value.

## See Also

### Configuring the experience

- [`allowedExperiences`](allowedexperiences.md) — The set of experiences the app supports.
- [`availableExperiences`](availableexperiences.md) — The allowed experiences that are available to use on the device at this time.
- [`AVExperienceController.Experiences`](experiences.md) — A structure that represents a collection of experiences to use with an experience controller.
- [`AVExperienceController.Experience`](experience-swift.enum.md) — The types of experiences the system supports.
- [`configuration`](configuration-swift.property.md) — The configuration options per experience.
- [`AVExperienceController.Configuration`](configuration-swift.struct.md) — Options that configure each experience.
