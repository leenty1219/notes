---
title: "AVCaptureEventInteraction"
path: /documentation/avkit/avcaptureeventinteraction
url: https://developer.apple.com/documentation/avkit/avcaptureeventinteraction
kind: class
module: AVKit
platforms: "iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+"
---

# AVCaptureEventInteraction

*Class*

An object that registers handlers to respond to capture events from system hardware buttons.

**Availability:** iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+

```swift
@MainActor class AVCaptureEventInteraction
```

## Overview

The system Camera app allows people to perform capture functions by pressing hardware buttons on their iOS device. UIKit apps can add similar functionality by using this type to register handlers that respond to interactions from device hardware.

> **Note**
>
>  In SwiftUI, respond to capture events from hardware buttons using [`onCameraCaptureEvent(isEnabled:action:)`](../swiftui/view/oncameracaptureevent(isenabled_action_)~53011c.md) and [`onCameraCaptureEvent(isEnabled:primaryAction:secondaryAction:)`](../swiftui/view/oncameracaptureevent(isenabled_primaryaction_secondaryaction_)~ebc9ae.md) instead.

The following example shows how to add a handler that captures a photo when a user presses a hardware button on their device.

```swift
class CameraViewController: UIViewController {
    
    /// An object that manages the camera functionality.
    private let camera = CameraModel()
    
    /// A capture event interaction to handle hardware button presses.
    private var eventInteraction: AVCaptureEventInteraction?
    
    override func viewDidLoad() {
        super.viewDidLoad()
        // Configure the app to take a photo on hardware button press.
        configureHardwareInteraction()
    }
    
    private func configureHardwareInteraction() {
        // Create a new capture event interaction with a handler that captures a photo.
        let interaction = AVCaptureEventInteraction { [weak self] event in
            // Capture a photo on "press up" of a hardware button.
            if event.phase == .ended {
                self?.camera.capturePhoto()
            }
        }
        // Add the interaction to the view controller's view.
        view.addInteraction(interaction)
        eventInteraction = interaction
    }
}
```

The event handler queries the capture event to determine its phase, and when the interaction ends, captures a photo.

> **Important**
>
>  You can only use this API for capture use cases. The system sends capture events only to apps that actively use the camera. Backgrounded capture apps, and apps not performing capture, don’t receive events.
>
> Adopting this API overrides default hardware button behavior, so apps must always respond appropriately to any events received. Failing to handle events results in a nonfunctional button that provides a poor user experience. If your app is temporarily unable to handle events, disable the interaction by setting its [`isEnabled`](avcaptureeventinteraction/isenabled.md) property to `false`, which restores the system button behavior.

## Topics

### Creating an interaction

- [`init(handler:)`](avcaptureeventinteraction/init(handler_)~738a56.md) — Creates a capture event interaction with a handler that responds to presses of hardware buttons.
- [`init(primary:secondary:)`](avcaptureeventinteraction/init(primary_secondary_)~07df25.md) — Creates a capture event interaction with handlers that respond independently to presses of hardware buttons.

### Inspecting the interaction

- [`isEnabled`](avcaptureeventinteraction/isenabled.md) — A Boolean value that indicates whether this capture event interaction is in an enabled state.
- [`defaultCaptureSoundDisabled`](avcaptureeventinteraction/defaultcapturesounddisabled.md) — A Boolean value that indicates whether the default sound is in a disabled state.

### Initializers

- [`init(eventHandler:)`](avcaptureeventinteraction/init(eventhandler_)~078cbb.md)
- [`init(primaryEventHandler:secondaryEventHandler:)`](avcaptureeventinteraction/init(primaryeventhandler_secondaryeventhandler_)~d95396.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`UIInteraction`](../uikit/uiinteraction.md) — The protocol that an interaction implements to access the view that owns it.

## See Also

### Capture events

- [`AVCaptureEvent`](avcaptureevent.md) — An object that describes a user interaction with a system hardware button.
- [`AVCaptureEventSound`](avcaptureeventsound.md) — A sound object for a capture event.
