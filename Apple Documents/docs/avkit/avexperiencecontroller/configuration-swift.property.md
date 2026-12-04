---
title: "configuration"
path: /documentation/avkit/avexperiencecontroller/configuration-swift.property
url: https://developer.apple.com/documentation/avkit/avexperiencecontroller/configuration-swift.property
kind: property
module: AVKit
platforms: "visionOS 2.0+"
---

# configuration

*Instance Property*

The configuration options per experience.

**Availability:** visionOS 2.0+

```swift
@MainActor final var configuration: AVExperienceController.Configuration
```

## Discussion

You may modify the configuration at any time, but after the [`experienceController(_:prepareForTransitionUsing:)`](delegate-swift.protocol/experiencecontroller(__preparefortransitionusing_)~2e9b09.md) delegate callback returns, the system copies the configuration and uses it for the ensuing transition. Further modifications affect subsequent transitions.

## See Also

### Configuring the experience

- [`allowedExperiences`](allowedexperiences.md) — The set of experiences the app supports.
- [`availableExperiences`](availableexperiences.md) — The allowed experiences that are available to use on the device at this time.
- [`AVExperienceController.Experiences`](experiences.md) — A structure that represents a collection of experiences to use with an experience controller.
- [`experience`](experience-swift.property.md) — The current experience.
- [`AVExperienceController.Experience`](experience-swift.enum.md) — The types of experiences the system supports.
- [`AVExperienceController.Configuration`](configuration-swift.struct.md) — Options that configure each experience.
