---
title: "interpolatingSpring(_:initialVelocity:)"
path: /documentation/swiftui/animation/interpolatingspring(_:initialvelocity:)
url: https://developer.apple.com/documentation/swiftui/animation/interpolatingspring(_:initialvelocity:)
kind: method
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# interpolatingSpring(_:initialVelocity:)

*Type Method*

An interpolating spring animation that uses a damped spring model to produce values in the range of one to zero.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
static func interpolatingSpring(_ spring: Spring, initialVelocity: Double = 0.0) -> Animation
```

## Discussion

These vales are used to interpolate within the `[from, to]` range of the animated property. Preserves velocity across overlapping animations by adding the effects of each animation.

## See Also

### Customizing spring animations

- [`spring`](spring.md) — A persistent spring animation. When mixed with other `spring()` or `interactiveSpring()` animations on the same property, each animation will be replaced by their successor, preserving velocity from one animation to the next. Optionally ...
- [`spring(_:blendDuration:)`](spring(__blendduration_)~d3ccea.md) — A persistent spring animation.
- [`spring(duration:bounce:blendDuration:)`](spring(duration_bounce_blendduration_)~9af929.md) — A persistent spring animation. When mixed with other `spring()` or `interactiveSpring()` animations on the same property, each animation will be replaced by their successor, preserving velocity from one animation to the next. Optionally ...
- [`spring(response:dampingFraction:blendDuration:)`](spring(response_dampingfraction_blendduration_)~3dc94e.md) — A persistent spring animation. When mixed with other `spring()` or `interactiveSpring()` animations on the same property, each animation will be replaced by their successor, preserving velocity from one animation to the next. Optionally ...
- [`interactiveSpring`](interactivespring.md) — A convenience for a `spring` animation with a lower `duration` value, intended for driving interactive animations.
- [`interactiveSpring(response:dampingFraction:blendDuration:)`](interactivespring(response_dampingfraction_blendduration_)~1b0b93.md) — A convenience for a `spring` animation with a lower `response` value, intended for driving interactive animations.
- [`interpolatingSpring`](interpolatingspring.md) — An interpolating spring animation that uses a damped spring model to produce values in the range [0, 1] that are then used to interpolate within the [from, to] range of the animated property. Preserves velocity across overlapping animati...
- [`interpolatingSpring(duration:bounce:initialVelocity:)`](interpolatingspring(duration_bounce_initialvelocity_)~e88d00.md) — An interpolating spring animation that uses a damped spring model to produce values in the range [0, 1] that are then used to interpolate within the [from, to] range of the animated property. Preserves velocity across overlapping animati...
- [`interpolatingSpring(mass:stiffness:damping:initialVelocity:)`](interpolatingspring(mass_stiffness_damping_initialvelocity_)~e88924.md) — An interpolating spring animation that uses a damped spring model to produce values in the range [0, 1] that are then used to interpolate within the [from, to] range of the animated property. Preserves velocity across overlapping animati...
