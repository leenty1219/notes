---
title: "AVExperienceController.Experiences"
path: /documentation/avkit/avexperiencecontroller/experiences
url: https://developer.apple.com/documentation/avkit/avexperiencecontroller/experiences
kind: struct
module: AVKit
platforms: "visionOS 2.0+"
---

# AVExperienceController.Experiences

*Structure*

A structure that represents a collection of experiences to use with an experience controller.

**Availability:** visionOS 2.0+

```swift
@preconcurrency struct Experiences
```

## Overview

When creating, choose between using [`only(_:)`](experiences/only(__)~172b6f.md) or [`recommended(excluding:including:)`](experiences/recommended(excluding_including_)~7d066b.md). Use [`only(_:)`](experiences/only(__)~172b6f.md) to specify the list of supported experiences. Use [`recommended(excluding:including:)`](experiences/recommended(excluding_including_)~7d066b.md) to include the default set of experiences appropriate for a given platform.

Experiences can be explicitly included or excluded from this list with the corresponding parameters.

## Topics

### Defining experiences

- [`only(_:)`](experiences/only(__)~172b6f.md) — Returns a set of experiences for the provided list.
- [`recommended(excluding:including:)`](experiences/recommended(excluding_including_)~7d066b.md) — Returns the recommended set of experiences.

## Relationships

### Conforms To

- [`Collection`](../../swift/collection.md) — A sequence whose elements can be traversed multiple times, nondestructively, and accessed by an indexed subscript.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Sequence`](../../swift/sequence.md) — A type that provides sequential, iterated access to its elements.

## See Also

### Configuring the experience

- [`allowedExperiences`](allowedexperiences.md) — The set of experiences the app supports.
- [`availableExperiences`](availableexperiences.md) — The allowed experiences that are available to use on the device at this time.
- [`experience`](experience-swift.property.md) — The current experience.
- [`AVExperienceController.Experience`](experience-swift.enum.md) — The types of experiences the system supports.
- [`configuration`](configuration-swift.property.md) — The configuration options per experience.
- [`AVExperienceController.Configuration`](configuration-swift.struct.md) — Options that configure each experience.
