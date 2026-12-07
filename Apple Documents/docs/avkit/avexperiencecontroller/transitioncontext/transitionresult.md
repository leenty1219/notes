---
title: "AVExperienceController.TransitionContext.TransitionResult"
path: /documentation/avkit/avexperiencecontroller/transitioncontext/transitionresult
url: https://developer.apple.com/documentation/avkit/avexperiencecontroller/transitioncontext/transitionresult
kind: enum
module: AVKit
platforms: "visionOS 2.0+"
---

# AVExperienceController.TransitionContext.TransitionResult

*Enumeration*

Describes the result of a transition.

**Availability:** visionOS 2.0+

```swift
@preconcurrency enum TransitionResult
```

## Overview

A transition can successfully complete to the `toExperience` or reverse back to the `fromExperience`.

## Topics

### Results

- [`AVExperienceController.TransitionContext.TransitionResult.completed`](transitionresult/completed.md)
- [`AVExperienceController.TransitionContext.TransitionResult.reversed(reason:)`](transitionresult/reversed(reason_)~37b2fd.md)

## Relationships

### Conforms To

- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Understanding transition results

- [`AVExperienceController.TransitionContext.Status`](status-swift.enum.md) — Describes the status of a transition.
- [`AVExperienceController.TransitionContext.ReversedReason`](reversedreason.md)
