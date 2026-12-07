---
title: "interpolatingSpring(mass:stiffness:damping:initialVelocity:)"
path: /documentation/swiftui/animation/interpolatingspring(mass:stiffness:damping:initialvelocity:)
url: https://developer.apple.com/documentation/swiftui/animation/interpolatingspring(mass:stiffness:damping:initialvelocity:)
kind: method
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# interpolatingSpring(mass:stiffness:damping:initialVelocity:)

*Type Method*

An interpolating spring animation that uses a damped spring model to produce values in the range [0, 1] that are then used to interpolate within the [from, to] range of the animated property. Preserves velocity across overlapping animations by adding the effects of each animation.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
static func interpolatingSpring(mass: Double = 1.0, stiffness: Double, damping: Double, initialVelocity: Double = 0.0) -> Animation
```

## Parameters

- `mass`: The mass of the object attached to the spring.
- `stiffness`: The stiffness of the spring.
- `damping`: The spring damping value.
- `initialVelocity`: The initial velocity of the spring, as a value in the range [0, 1] representing the magnitude of the value being animated.

## Return Value

A spring animation.

## See Also

### Customizing spring animations

- [`spring`](spring.md) — A persistent spring animation. When mixed with other `spring()` or `interactiveSpring()` animations on the same property, each animation will be replaced by their successor, preserving velocity from one animation to the next. Optionally ...
- [`spring(_:blendDuration:)`](spring(__blendduration_)~d3ccea.md) — A persistent spring animation.
- [`spring(duration:bounce:blendDuration:)`](spring(duration_bounce_blendduration_)~9af929.md) — A persistent spring animation. When mixed with other `spring()` or `interactiveSpring()` animations on the same property, each animation will be replaced by their successor, preserving velocity from one animation to the next. Optionally ...
- [`spring(response:dampingFraction:blendDuration:)`](spring(response_dampingfraction_blendduration_)~3dc94e.md) — A persistent spring animation. When mixed with other `spring()` or `interactiveSpring()` animations on the same property, each animation will be replaced by their successor, preserving velocity from one animation to the next. Optionally ...
- [`interactiveSpring`](interactivespring.md) — A convenience for a `spring` animation with a lower `duration` value, intended for driving interactive animations.
- [`interactiveSpring(response:dampingFraction:blendDuration:)`](interactivespring(response_dampingfraction_blendduration_)~1b0b93.md) — A convenience for a `spring` animation with a lower `response` value, intended for driving interactive animations.
- [`interpolatingSpring`](interpolatingspring.md) — An interpolating spring animation that uses a damped spring model to produce values in the range [0, 1] that are then used to interpolate within the [from, to] range of the animated property. Preserves velocity across overlapping animati...
- [`interpolatingSpring(_:initialVelocity:)`](interpolatingspring(__initialvelocity_)~175e0e.md) — An interpolating spring animation that uses a damped spring model to produce values in the range of one to zero.
- [`interpolatingSpring(duration:bounce:initialVelocity:)`](interpolatingspring(duration_bounce_initialvelocity_)~e88d00.md) — An interpolating spring animation that uses a damped spring model to produce values in the range [0, 1] that are then used to interpolate within the [from, to] range of the animated property. Preserves velocity across overlapping animati...
