---
title: "AccessibilityZoomGestureAction"
path: /documentation/swiftui/accessibilityzoomgestureaction
url: https://developer.apple.com/documentation/swiftui/accessibilityzoomgestureaction
kind: struct
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AccessibilityZoomGestureAction

*Structure*

Position and direction information of a zoom gesture that someone performs with an assistive technology like VoiceOver.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
struct AccessibilityZoomGestureAction
```

## Topics

### Getting the action’s direction

- [`direction`](accessibilityzoomgestureaction/direction-swift.property.md) — The zoom gesture’s direction.
- [`AccessibilityZoomGestureAction.Direction`](accessibilityzoomgestureaction/direction-swift.enum.md) — A direction that matches the movement of a zoom gesture performed by an assistive technology, such as a swipe up and down in Voiceover’s zoom rotor.

### Getting location information

- [`location`](accessibilityzoomgestureaction/location.md) — The zoom gesture’s activation point, normalized to the accessibility element’s frame.
- [`point`](accessibilityzoomgestureaction/point.md) — The zoom gesture’s activation point within the window’s coordinate space.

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
- [`AccessibilityDirectTouchOptions`](accessibilitydirecttouchoptions.md) — An option set that defines the functionality of a view’s direct touch area.
