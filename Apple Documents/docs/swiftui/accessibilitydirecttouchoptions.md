---
title: "AccessibilityDirectTouchOptions"
path: /documentation/swiftui/accessibilitydirecttouchoptions
url: https://developer.apple.com/documentation/swiftui/accessibilitydirecttouchoptions
kind: struct
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# AccessibilityDirectTouchOptions

*Structure*

An option set that defines the functionality of a view’s direct touch area.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
struct AccessibilityDirectTouchOptions
```

## Topics

### Getting the options

- [`requiresActivation`](accessibilitydirecttouchoptions/requiresactivation.md) — Prevents touch passthrough with the direct touch area until an assistive technology, such as VoiceOver, has activated the direct touch area through a user action, for example a double tap.
- [`silentOnTouch`](accessibilitydirecttouchoptions/silentontouch.md) — Allows a direct touch area to immediately receive touch events without an assitive technology, such as VoiceOver, speaking. Appropriate for apps that provide direct audio feedback on touch that would conflict with speech feedback.

### Creating a set of options

- [`init(rawValue:)`](accessibilitydirecttouchoptions/init(rawvalue_)~856649.md) — Create a set of direct touch options

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Making gestures accessible

- [`accessibilityActivationPoint(_:)`](view/accessibilityactivationpoint(__)~8024ca.md) — The activation point for an element is the location assistive technologies use to initiate gestures.
- [`accessibilityActivationPoint(_:isEnabled:)`](view/accessibilityactivationpoint(__isenabled_)~1474ec.md) — The activation point for an element is the location assistive technologies use to initiate gestures.
- [`accessibilityDragPoint(_:description:)`](view/accessibilitydragpoint(__description_)~da0e54.md) — The point an assistive technology should use to begin a drag interaction.
- [`accessibilityDragPoint(_:description:isEnabled:)`](view/accessibilitydragpoint(__description_isenabled_)~0267af.md) — The point an assistive technology should use to begin a drag interaction.
- [`accessibilityDropPoint(_:description:)`](view/accessibilitydroppoint(__description_)~fb401f.md) — The point an assistive technology should use to end a drag interaction.
- [`accessibilityDropPoint(_:description:isEnabled:)`](view/accessibilitydroppoint(__description_isenabled_)~7e6547.md) — The point an assistive technology should use to end a drag interaction.
- [`accessibilityDirectTouch(_:options:)`](view/accessibilitydirecttouch(__options_)~eaa0c6.md) — Explicitly set whether this accessibility element is a direct touch area. Direct touch areas passthrough touch events to the app rather than being handled through an assistive technology, such as VoiceOver. The modifier accepts an option...
- [`accessibilityZoomAction(_:)`](view/accessibilityzoomaction(__)~05230c.md) — Adds an accessibility zoom action to the view. Actions allow assistive technologies, such as VoiceOver, to interact with the view by invoking the action.
- [`AccessibilityZoomGestureAction`](accessibilityzoomgestureaction.md) — Position and direction information of a zoom gesture that someone performs with an assistive technology like VoiceOver.
