---
title: "AVExperienceController.TransitionContext.ReversedReason"
path: /documentation/avkit/avexperiencecontroller/transitioncontext/reversedreason
url: https://developer.apple.com/documentation/avkit/avexperiencecontroller/transitioncontext/reversedreason
kind: enum
module: AVKit
platforms: "visionOS 2.0+"
---

# AVExperienceController.TransitionContext.ReversedReason

*Enumeration*

**Availability:** visionOS 2.0+

```swift
@preconcurrency enum ReversedReason
```

## Topics

### Reasons

- [`AVExperienceController.TransitionContext.ReversedReason.invalidConfiguration`](reversedreason/invalidconfiguration.md) — A transition could not be completed because some required configuration was unavailable.
- [`AVExperienceController.TransitionContext.ReversedReason.invalidExperience`](reversedreason/invalidexperience.md) — A transition was attempted with an experience that cannot be transitioned to.
- [`AVExperienceController.TransitionContext.ReversedReason.transitionCancelled`](reversedreason/transitioncancelled.md) — A transition in progress has been cancelled.
- [`AVExperienceController.TransitionContext.ReversedReason.transitionFailed`](reversedreason/transitionfailed.md) — A transition has failed.
- [`AVExperienceController.TransitionContext.ReversedReason.transitionInProgress`](reversedreason/transitioninprogress.md) — A transition was attempted while another transition was in progress.

## Relationships

### Conforms To

- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Understanding transition results

- [`AVExperienceController.TransitionContext.Status`](status-swift.enum.md) — Describes the status of a transition.
- [`AVExperienceController.TransitionContext.TransitionResult`](transitionresult.md) — Describes the result of a transition.
