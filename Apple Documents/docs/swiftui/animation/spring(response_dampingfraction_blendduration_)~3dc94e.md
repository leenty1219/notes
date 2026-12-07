---
title: "spring(response:dampingFraction:blendDuration:)"
path: /documentation/swiftui/animation/spring(response:dampingfraction:blendduration:)
url: https://developer.apple.com/documentation/swiftui/animation/spring(response:dampingfraction:blendduration:)
kind: method
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# spring(response:dampingFraction:blendDuration:)

*Type Method*

A persistent spring animation. When mixed with other `spring()` or `interactiveSpring()` animations on the same property, each animation will be replaced by their successor, preserving velocity from one animation to the next. Optionally blends the response values between springs over a time period.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
static func spring(response: Double = 0.5, dampingFraction: Double = 0.825, blendDuration: TimeInterval = 0) -> Animation
```

## Parameters

- `response`: The stiffness of the spring, defined as an approximate duration in seconds. A value of zero requests an infinitely-stiff spring, suitable for driving interactive animations.
- `dampingFraction`: The amount of drag applied to the value being animated, as a fraction of an estimate of amount needed to produce critical damping.
- `blendDuration`: The duration in seconds over which to interpolate changes to the response value of the spring.

## Return Value

A spring animation.

## See Also

### Customizing spring animations

- [`spring`](spring.md) — A persistent spring animation. When mixed with other `spring()` or `interactiveSpring()` animations on the same property, each animation will be replaced by their successor, preserving velocity from one animation to the next. Optionally ...
- [`spring(_:blendDuration:)`](spring(__blendduration_)~d3ccea.md) — A persistent spring animation.
- [`spring(duration:bounce:blendDuration:)`](spring(duration_bounce_blendduration_)~9af929.md) — A persistent spring animation. When mixed with other `spring()` or `interactiveSpring()` animations on the same property, each animation will be replaced by their successor, preserving velocity from one animation to the next. Optionally ...
- [`interactiveSpring`](interactivespring.md) — A convenience for a `spring` animation with a lower `duration` value, intended for driving interactive animations.
- [`interactiveSpring(response:dampingFraction:blendDuration:)`](interactivespring(response_dampingfraction_blendduration_)~1b0b93.md) — A convenience for a `spring` animation with a lower `response` value, intended for driving interactive animations.
- [`interpolatingSpring`](interpolatingspring.md) — An interpolating spring animation that uses a damped spring model to produce values in the range [0, 1] that are then used to interpolate within the [from, to] range of the animated property. Preserves velocity across overlapping animati...
- [`interpolatingSpring(_:initialVelocity:)`](interpolatingspring(__initialvelocity_)~175e0e.md) — An interpolating spring animation that uses a damped spring model to produce values in the range of one to zero.
- [`interpolatingSpring(duration:bounce:initialVelocity:)`](interpolatingspring(duration_bounce_initialvelocity_)~e88d00.md) — An interpolating spring animation that uses a damped spring model to produce values in the range [0, 1] that are then used to interpolate within the [from, to] range of the animated property. Preserves velocity across overlapping animati...
- [`interpolatingSpring(mass:stiffness:damping:initialVelocity:)`](interpolatingspring(mass_stiffness_damping_initialvelocity_)~e88924.md) — An interpolating spring animation that uses a damped spring model to produce values in the range [0, 1] that are then used to interpolate within the [from, to] range of the animated property. Preserves velocity across overlapping animati...
