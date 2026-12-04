---
title: "spring(duration:bounce:blendDuration:)"
path: /documentation/swiftui/animation/spring(duration:bounce:blendduration:)
url: https://developer.apple.com/documentation/swiftui/animation/spring(duration:bounce:blendduration:)
kind: method
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# spring(duration:bounce:blendDuration:)

*Type Method*

A persistent spring animation. When mixed with other `spring()` or `interactiveSpring()` animations on the same property, each animation will be replaced by their successor, preserving velocity from one animation to the next. Optionally blends the duration values between springs over a time period.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@export(implementation) static func spring(duration: TimeInterval = 0.5, bounce: Double = 0.0, blendDuration: Double = 0) -> Animation
```

## Parameters

- `duration`: The perceptual duration, which defines the pace of the spring. This is approximately equal to the settling duration, but for very bouncy springs, will be the duration of the period of oscillation for the spring.
- `bounce`: How bouncy the spring should be. A value of 0 indicates no bounces (a critically damped spring), positive values indicate increasing amounts of bounciness up to a maximum of 1.0 (corresponding to undamped oscillation), and negative values indicate overdamped springs with a minimum value of -1.0.
- `blendDuration`: The duration in seconds over which to interpolate changes to the duration.

## Return Value

A spring animation.

## See Also

### Customizing spring animations

- [`spring`](spring.md) — A persistent spring animation. When mixed with other `spring()` or `interactiveSpring()` animations on the same property, each animation will be replaced by their successor, preserving velocity from one animation to the next. Optionally ...
- [`spring(_:blendDuration:)`](spring(__blendduration_)~d3ccea.md) — A persistent spring animation.
- [`spring(response:dampingFraction:blendDuration:)`](spring(response_dampingfraction_blendduration_)~3dc94e.md) — A persistent spring animation. When mixed with other `spring()` or `interactiveSpring()` animations on the same property, each animation will be replaced by their successor, preserving velocity from one animation to the next. Optionally ...
- [`interactiveSpring`](interactivespring.md) — A convenience for a `spring` animation with a lower `duration` value, intended for driving interactive animations.
- [`interactiveSpring(response:dampingFraction:blendDuration:)`](interactivespring(response_dampingfraction_blendduration_)~1b0b93.md) — A convenience for a `spring` animation with a lower `response` value, intended for driving interactive animations.
- [`interpolatingSpring`](interpolatingspring.md) — An interpolating spring animation that uses a damped spring model to produce values in the range [0, 1] that are then used to interpolate within the [from, to] range of the animated property. Preserves velocity across overlapping animati...
- [`interpolatingSpring(_:initialVelocity:)`](interpolatingspring(__initialvelocity_)~175e0e.md) — An interpolating spring animation that uses a damped spring model to produce values in the range of one to zero.
- [`interpolatingSpring(duration:bounce:initialVelocity:)`](interpolatingspring(duration_bounce_initialvelocity_)~e88d00.md) — An interpolating spring animation that uses a damped spring model to produce values in the range [0, 1] that are then used to interpolate within the [from, to] range of the animated property. Preserves velocity across overlapping animati...
- [`interpolatingSpring(mass:stiffness:damping:initialVelocity:)`](interpolatingspring(mass_stiffness_damping_initialvelocity_)~e88924.md) — An interpolating spring animation that uses a damped spring model to produce values in the range [0, 1] that are then used to interpolate within the [from, to] range of the animated property. Preserves velocity across overlapping animati...
