---
title: "CustomAnimation"
path: /documentation/swiftui/customanimation
url: https://developer.apple.com/documentation/swiftui/customanimation
kind: protocol
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# CustomAnimation

*Protocol*

A type that defines how an animatable value changes over time.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
@preconcurrency protocol CustomAnimation : Hashable, Sendable
```

## Overview

Use this protocol to create a type that changes an animatable value over time, which produces a custom visual transition of a view. For example, the follow code changes an animatable value using an elastic ease-in ease-out function:

```swift
struct ElasticEaseInEaseOutAnimation: CustomAnimation {
    let duration: TimeInterval

    func animate<V>(value: V, time: TimeInterval, context: inout AnimationContext<V>) -> V? where V : VectorArithmetic {
        if time > duration { return nil } // The animation has finished.

        let p = time / duration
        let s = sin((20 * p - 11.125) * ((2 * Double.pi) / 4.5))
        if p < 0.5 {
            return value.scaled(by: -(pow(2, 20 * p - 10) * s) / 2)
        } else {
            return value.scaled(by: (pow(2, -20 * p + 10) * s) / 2 + 1)
        }
    }
}
```

> **Note**
>
> To maintain state during the life span of a custom animation, use the [`state`](animationcontext/state.md) property available on the `context` parameter value. You can also use context’s [`environment`](animationcontext/environment.md) property to retrieve environment values from the view that created the custom animation. For more information, see [`AnimationContext`](animationcontext.md).

To create an [`Animation`](animation.md) instance of a custom animation, use the [`init(_:)`](animation/init(__)~00a2b9.md) initializer, passing in an instance of a custom animation; for example:

```swift
Animation(ElasticEaseInEaseOutAnimation(duration: 5.0))
```

To help make view code more readable, extend [`Animation`](animation.md) and add a static property and function that returns an `Animation` instance of a custom animation. For example, the following code adds the static property `elasticEaseInEaseOut` that returns the elastic ease-in ease-out animation with a default duration of `0.35` seconds. Next, the code adds a method that returns the animation with a specified duration.

```swift
extension Animation {
    static var elasticEaseInEaseOut: Animation { elasticEaseInEaseOut(duration: 0.35) }
    static func elasticEaseInEaseOut(duration: TimeInterval) -> Animation {
        Animation(ElasticEaseInEaseOutAnimation(duration: duration))
    }
}
```

To animate a view with the elastic ease-in ease-out animation, a view calls either `.elasticEaseInEaseOut` or `.elasticEaseInEaseOut(duration:)`. For example, the follow code includes an Animate button that, when clicked, animates a circle as it moves from one edge of the view to the other, using the elastic ease-in ease-out animation with a duration of `5` seconds:

```swift
struct ElasticEaseInEaseOutView: View {
    @State private var isActive = false

    var body: some View {
        VStack(alignment: isActive ? .trailing : .leading) {
            Circle()
                .frame(width: 100.0)
                .foregroundColor(.accentColor)

            Button("Animate") {
                withAnimation(.elasticEaseInEaseOut(duration: 5.0)) {
                    isActive.toggle()
                }
            }
            .frame(maxWidth: .infinity)
        }
        .padding()
    }
}
```

## Topics

### Animating a value

- [`animate(value:time:context:)`](customanimation/animate(value_time_context_)~f6fa7f.md) — Calculates the value of the animation at the specified time.

### Getting the velocity

- [`velocity(value:time:context:)`](customanimation/velocity(value_time_context_)~994e95.md) — Calculates the velocity of the animation at a specified time.

### Determining whether to merge

- [`shouldMerge(previous:value:time:context:)`](customanimation/shouldmerge(previous_value_time_context_)~970a9e.md) — Determines whether an instance of the animation can merge with other running animations.

## Relationships

### Inherits From

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating custom animations

- [`AnimationContext`](animationcontext.md) — Contextual values that a custom animation can use to manage state and access a view’s environment.
- [`AnimationState`](animationstate.md) — A container that stores the state for a custom animation.
- [`AnimationStateKey`](animationstatekey.md) — A key for accessing animation state values.
- [`UnitCurve`](unitcurve.md) — A  function defined by a two-dimensional curve that maps an input progress in the range [0,1] to an output progress that is also in the range [0,1]. By changing the shape of the curve, the effective speed of an animation or other interpo...
- [`Spring`](spring.md) — A representation of a spring’s motion.
