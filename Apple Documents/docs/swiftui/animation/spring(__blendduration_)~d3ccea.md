---
title: "spring(_:blendDuration:)"
path: /documentation/swiftui/animation/spring(_:blendduration:)
url: https://developer.apple.com/documentation/swiftui/animation/spring(_:blendduration:)
kind: method
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# spring(_:blendDuration:)

*Type Method*

A persistent spring animation.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
static func spring(_ spring: Spring, blendDuration: TimeInterval = 0.0) -> Animation
```

## Discussion

When mixed with other `spring()` or `interactiveSpring()` animations on the same property, each animation will be replaced by their successor, preserving velocity from one animation to the next. Optionally blends the duration values between springs over a time period.

## See Also

### Customizing spring animations

- [`spring`](spring.md) — A persistent spring animation. When mixed with other `spring()` or `interactiveSpring()` animations on the same property, each animation will be replaced by their successor, preserving velocity from one animation to the next. Optionally ...
- [`spring(duration:bounce:blendDuration:)`](spring(duration_bounce_blendduration_)~9af929.md) — A persistent spring animation. When mixed with other `spring()` or `interactiveSpring()` animations on the same property, each animation will be replaced by their successor, preserving velocity from one animation to the next. Optionally ...
- [`spring(response:dampingFraction:blendDuration:)`](spring(response_dampingfraction_blendduration_)~3dc94e.md) — A persistent spring animation. When mixed with other `spring()` or `interactiveSpring()` animations on the same property, each animation will be replaced by their successor, preserving velocity from one animation to the next. Optionally ...
- [`interactiveSpring`](interactivespring.md) — A convenience for a `spring` animation with a lower `duration` value, intended for driving interactive animations.
- [`interactiveSpring(response:dampingFraction:blendDuration:)`](interactivespring(response_dampingfraction_blendduration_)~1b0b93.md) — A convenience for a `spring` animation with a lower `response` value, intended for driving interactive animations.
- [`interpolatingSpring`](interpolatingspring.md) — An interpolating spring animation that uses a damped spring model to produce values in the range [0, 1] that are then used to interpolate within the [from, to] range of the animated property. Preserves velocity across overlapping animati...
- [`interpolatingSpring(_:initialVelocity:)`](interpolatingspring(__initialvelocity_)~175e0e.md) — An interpolating spring animation that uses a damped spring model to produce values in the range of one to zero.
- [`interpolatingSpring(duration:bounce:initialVelocity:)`](interpolatingspring(duration_bounce_initialvelocity_)~e88d00.md) — An interpolating spring animation that uses a damped spring model to produce values in the range [0, 1] that are then used to interpolate within the [from, to] range of the animated property. Preserves velocity across overlapping animati...
- [`interpolatingSpring(mass:stiffness:damping:initialVelocity:)`](interpolatingspring(mass_stiffness_damping_initialvelocity_)~e88924.md) — An interpolating spring animation that uses a damped spring model to produce values in the range [0, 1] that are then used to interpolate within the [from, to] range of the animated property. Preserves velocity across overlapping animati...
