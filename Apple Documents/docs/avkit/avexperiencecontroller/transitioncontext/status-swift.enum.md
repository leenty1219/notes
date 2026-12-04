---
title: "AVExperienceController.TransitionContext.Status"
path: /documentation/avkit/avexperiencecontroller/transitioncontext/status-swift.enum
url: https://developer.apple.com/documentation/avkit/avexperiencecontroller/transitioncontext/status-swift.enum
kind: enum
module: AVKit
platforms: "visionOS 2.0+"
---

# AVExperienceController.TransitionContext.Status

*Enumeration*

Describes the status of a transition.

**Availability:** visionOS 2.0+

```swift
@preconcurrency enum Status
```

## Overview

Transitions go through a sequence of `Status`s as they progress.

## Topics

### Statuses

- [`AVExperienceController.TransitionContext.Status.preparing`](status-swift.enum/preparing.md) — The transition is preparing for `toExperience`.
- [`AVExperienceController.TransitionContext.Status.transitioning`](status-swift.enum/transitioning.md) — The transition is in progress.
- [`AVExperienceController.TransitionContext.Status.finished(result:)`](status-swift.enum/finished(result_)~06977e.md) — Transition finished. Perform cleanup based on result.

## Relationships

### Conforms To

- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Understanding transition results

- [`AVExperienceController.TransitionContext.TransitionResult`](transitionresult.md) — Describes the result of a transition.
- [`AVExperienceController.TransitionContext.ReversedReason`](reversedreason.md)
