---
title: "AnimationCompletionCriteria"
path: /documentation/swiftui/animationcompletioncriteria
url: https://developer.apple.com/documentation/swiftui/animationcompletioncriteria
kind: struct
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# AnimationCompletionCriteria

*Structure*

The criteria that determines when an animation is considered finished.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
struct AnimationCompletionCriteria
```

## Topics

### Getting the completion criteria

- [`logicallyComplete`](animationcompletioncriteria/logicallycomplete.md) — The animation has logically completed, but may still be in its long tail.
- [`removed`](animationcompletioncriteria/removed.md) — The entire animation is finished and will now be removed.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Adding state-based animation to an action

- [`withAnimation(_:_:)`](withanimation(____)~b00782.md) — Returns the result of recomputing the view’s body with the provided animation.
- [`withAnimation(_:completionCriteria:_:completion:)`](withanimation(__completioncriteria___completion_)~f00762.md) — Returns the result of recomputing the view’s body with the provided animation, and runs the completion when all animations are complete.
- [`Animation`](animation.md) — The way a view changes over time to create a smooth visual transition from one state to another.
