---
title: "Animation"
path: /documentation/swiftui/animation
url: https://developer.apple.com/documentation/swiftui/animation
kind: struct
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Animation

*Structure*

The way a view changes over time to create a smooth visual transition from one state to another.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@frozen struct Animation
```

## Mentioned in

- [Unifying your app’s animations](unifying-your-app-s-animations.md)

## Overview

An `Animation` provides a visual transition of a view when a state value changes from one value to another. The characteristics of this transition vary according to the animation type. For instance, a [`linear`](animation/linear.md) animation provides a mechanical feel to the animation because its speed is consistent from start to finish. In contrast, an animation that uses easing, like [`easeOut`](animation/easeout.md), offers a more natural feel by varying the acceleration of the animation.

To apply an animation to a view, add the [`animation(_:value:)`](view/animation(__value_)~f78798.md) modifier, and specify both an animation type and the value to animate. For instance, the [`Circle`](circle.md) view in the following code performs an [`easeIn`](animation/easein.md) animation each time the state variable `scale` changes:

```swift
struct ContentView: View {
    @State private var scale = 0.5

    var body: some View {
        VStack {
            Circle()
                .scaleEffect(scale)
                .animation(.easeIn, value: scale)
            HStack {
                Button("+") { scale += 0.1 }
                Button("-") { scale -= 0.1 }
            }
        }
        .padding()
    }
```

When the value of `scale` changes, the modifier [`scaleEffect(_:anchor:)`](view/scaleeffect(__anchor_)~529f57.md) resizes [`Circle`](circle.md) according to the new value. SwiftUI can animate the transition between sizes because [`Circle`](circle.md) conforms to the [`Shape`](shape.md) protocol. Shapes in SwiftUI conform to the [`Animatable`](animatable.md) protocol, which describes how to animate a property of a view.

In addition to adding an animation to a view, you can also configure the animation by applying animation modifiers to the animation type. For example, you can:

- Delay the start of the animation by using the [`delay(_:)`](animation/delay(__)~2b0911.md) modifier.
- Repeat the animation by using the [`repeatCount(_:autoreverses:)`](animation/repeatcount(__autoreverses_)~8c0168.md) or [`repeatForever(autoreverses:)`](animation/repeatforever(autoreverses_)~9e6a54.md) modifiers.
- Change the speed of the animation by using the [`speed(_:)`](animation/speed(__)~e9ebe4.md) modifier.

For example, the [`Circle`](circle.md) view in the following code repeats the [`easeIn`](animation/easein.md) animation three times by using the [`repeatCount(_:autoreverses:)`](animation/repeatcount(__autoreverses_)~8c0168.md) modifier:

```swift
struct ContentView: View {
    @State private var scale = 0.5

    var body: some View {
        VStack {
            Circle()
                .scaleEffect(scale)
                .animation(.easeIn.repeatCount(3), value: scale)
            HStack {
                Button("+") { scale += 0.1 }
                Button("-") { scale -= 0.1 }
            }
        }
        .padding()
    }
}
```

A view can also perform an animation when a binding value changes. To specify the animation type on a binding, call its [`animation(_:)`](binding/animation(__)~c3b545.md) method. For example, the view in the following code performs a [`linear`](animation/linear.md) animation, moving the box truck between the leading and trailing edges of the view. The truck moves each time a person clicks the [`Toggle`](toggle.md) control, which changes the value of the `$isTrailing` binding.

```swift
struct ContentView: View {
    @State private var isTrailing = false

    var body: some View {
       VStack(alignment: isTrailing ? .trailing : .leading) {
            Image(systemName: "box.truck")
                .font(.system(size: 64))

            Toggle("Move to trailing edge",
                   isOn: $isTrailing.animation(.linear))
        }
    }
}
```

## Topics

### Getting the default animation

- [`default`](animation/default.md) — A default animation instance.

### Getting linear animations

- [`linear`](animation/linear.md) — An animation that moves at a constant speed.
- [`linear(duration:)`](animation/linear(duration_)~061188.md) — An animation that moves at a constant speed during a specified duration.

### Getting eased animations

- [`easeIn`](animation/easein.md) — An animation that starts slowly and then increases speed towards the end of the movement.
- [`easeIn(duration:)`](animation/easein(duration_)~6c9d23.md) — An animation with a specified duration that starts slowly and then increases speed towards the end of the movement.
- [`easeOut`](animation/easeout.md) — An animation that starts quickly and then slows towards the end of the movement.
- [`easeOut(duration:)`](animation/easeout(duration_)~f89f78.md) — An animation with a specified duration that starts quickly and then slows towards the end of the movement.
- [`easeInOut`](animation/easeinout.md) — An animation that combines the behaviors of in and out easing animations.
- [`easeInOut(duration:)`](animation/easeinout(duration_)~4ef1e6.md) — An animation with a specified duration that combines the behaviors of in and out easing animations.

### Getting built-in spring animations

- [`bouncy`](animation/bouncy.md) — A spring animation with a predefined duration and higher amount of bounce.
- [`bouncy(duration:extraBounce:)`](animation/bouncy(duration_extrabounce_)~a91f5a.md) — A spring animation with a predefined duration and higher amount of bounce that can be tuned.
- [`smooth`](animation/smooth.md) — A smooth spring animation with a predefined duration and no bounce.
- [`smooth(duration:extraBounce:)`](animation/smooth(duration_extrabounce_)~f5f6f4.md) — A smooth spring animation with a predefined duration and no bounce that can be tuned.
- [`snappy`](animation/snappy.md) — A spring animation with a predefined duration and small amount of bounce that feels more snappy.
- [`snappy(duration:extraBounce:)`](animation/snappy(duration_extrabounce_)~2ee2de.md) — A spring animation with a predefined duration and small amount of bounce that feels more snappy and can be tuned.

### Customizing spring animations

- [`spring`](animation/spring.md) — A persistent spring animation. When mixed with other `spring()` or `interactiveSpring()` animations on the same property, each animation will be replaced by their successor, preserving velocity from one animation to the next. Optionally ...
- [`spring(_:blendDuration:)`](animation/spring(__blendduration_)~d3ccea.md) — A persistent spring animation.
- [`spring(duration:bounce:blendDuration:)`](animation/spring(duration_bounce_blendduration_)~9af929.md) — A persistent spring animation. When mixed with other `spring()` or `interactiveSpring()` animations on the same property, each animation will be replaced by their successor, preserving velocity from one animation to the next. Optionally ...
- [`spring(response:dampingFraction:blendDuration:)`](animation/spring(response_dampingfraction_blendduration_)~3dc94e.md) — A persistent spring animation. When mixed with other `spring()` or `interactiveSpring()` animations on the same property, each animation will be replaced by their successor, preserving velocity from one animation to the next. Optionally ...
- [`interactiveSpring`](animation/interactivespring.md) — A convenience for a `spring` animation with a lower `duration` value, intended for driving interactive animations.
- [`interactiveSpring(response:dampingFraction:blendDuration:)`](animation/interactivespring(response_dampingfraction_blendduration_)~1b0b93.md) — A convenience for a `spring` animation with a lower `response` value, intended for driving interactive animations.
- [`interpolatingSpring`](animation/interpolatingspring.md) — An interpolating spring animation that uses a damped spring model to produce values in the range [0, 1] that are then used to interpolate within the [from, to] range of the animated property. Preserves velocity across overlapping animati...
- [`interpolatingSpring(_:initialVelocity:)`](animation/interpolatingspring(__initialvelocity_)~175e0e.md) — An interpolating spring animation that uses a damped spring model to produce values in the range of one to zero.
- [`interpolatingSpring(duration:bounce:initialVelocity:)`](animation/interpolatingspring(duration_bounce_initialvelocity_)~e88d00.md) — An interpolating spring animation that uses a damped spring model to produce values in the range [0, 1] that are then used to interpolate within the [from, to] range of the animated property. Preserves velocity across overlapping animati...
- [`interpolatingSpring(mass:stiffness:damping:initialVelocity:)`](animation/interpolatingspring(mass_stiffness_damping_initialvelocity_)~e88924.md) — An interpolating spring animation that uses a damped spring model to produce values in the range [0, 1] that are then used to interpolate within the [from, to] range of the animated property. Preserves velocity across overlapping animati...

### Creating custom animations

- [`init(_:)`](animation/init(__)~00a2b9.md) — Create an `Animation` that contains the specified custom animation.
- [`timingCurve(_:duration:)`](animation/timingcurve(__duration_)~a3f4d1.md) — Creates a new animation with speed controlled by the given curve.
- [`timingCurve(_:_:_:_:duration:)`](animation/timingcurve(________duration_)~8eed16.md) — An animation created from a cubic Bézier timing curve.

### Configuring an animation

- [`delay(_:)`](animation/delay(__)~2b0911.md) — Delays the start of the animation by the specified number of seconds.
- [`repeatCount(_:autoreverses:)`](animation/repeatcount(__autoreverses_)~8c0168.md) — Repeats the animation for a specific number of times.
- [`repeatForever(autoreverses:)`](animation/repeatforever(autoreverses_)~9e6a54.md) — Repeats the animation for the lifespan of the view containing the animation.
- [`speed(_:)`](animation/speed(__)~e9ebe4.md) — Changes the duration of an animation by adjusting its speed.

### Instance Properties

- [`base`](animation/base.md)

### Instance Methods

- [`animate(value:time:context:)`](animation/animate(value_time_context_)~f6fa7f.md) — Calculates the current value of the animation.
- [`logicallyComplete(after:)`](animation/logicallycomplete(after_)~2fea67.md) — Causes the animation to report logical completion after the specified duration, if it has not already logically completed.
- [`shouldMerge(previous:value:time:context:)`](animation/shouldmerge(previous_value_time_context_)~970a9e.md) — Returns a Boolean value that indicates whether the current animation should merge with a previous animation.
- [`velocity(value:time:context:)`](animation/velocity(value_time_context_)~994e95.md) — Calculates the current velocity of the animation.

### Type Properties

- [`systemOverlayAppearance`](animation/systemoverlayappearance.md) — Animation used when system overlays appear.
- [`systemOverlayDelayedDisappearance`](animation/systemoverlaydelayeddisappearance.md) — Animation used when system overlays disappear, with a delay equal to `systemOverlayDisappearanceDelay`.
- [`systemOverlayDisappearance`](animation/systemoverlaydisappearance.md) — Animation used when system overlays disappear.
- [`systemOverlayDisappearanceDelay`](animation/systemoverlaydisappearancedelay.md) — The length of time system overlays remain visible before disappearing.

### Type Methods

- [`interactiveSpring(duration:extraBounce:blendDuration:)`](animation/interactivespring(duration_extrabounce_blendduration_)~9f17b9.md) — A convenience for a `spring` animation with a lower `response` value, intended for driving interactive animations.

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomReflectable`](../swift/customreflectable.md) — A type that explicitly supplies its own mirror.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Adding state-based animation to an action

- [`withAnimation(_:_:)`](withanimation(____)~b00782.md) — Returns the result of recomputing the view’s body with the provided animation.
- [`withAnimation(_:completionCriteria:_:completion:)`](withanimation(__completioncriteria___completion_)~f00762.md) — Returns the result of recomputing the view’s body with the provided animation, and runs the completion when all animations are complete.
- [`AnimationCompletionCriteria`](animationcompletioncriteria.md) — The criteria that determines when an animation is considered finished.
