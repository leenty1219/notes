---
title: "AVCaptureView"
path: /documentation/avkit/avcaptureview
url: https://developer.apple.com/documentation/avkit/avcaptureview
kind: class
module: AVKit
platforms: "macOS 10.10+"
---

# AVCaptureView

*Class*

A view that displays standard user interface controls for capturing media data.

**Availability:** macOS 10.10+

```swift
class AVCaptureView
```

## Topics

### Configuring the capture session

- [`session`](avcaptureview/session.md) — The view’s associated capture session.
- [`setSession(_:showVideoPreview:showAudioPreview:)`](avcaptureview/setsession(__showvideopreview_showaudiopreview_)~2d0935.md) — Sets the view’s capture session.

### Customizing the view

- [`controlsStyle`](avcaptureview/controlsstyle.md) — The style of the capture controls presented by the view.
- [`AVCaptureViewControlsStyle`](avcaptureviewcontrolsstyle.md) — Constants that describe the capture view’s supported controls styles.
- [`videoGravity`](avcaptureview/videogravity.md) — A string value that defines how the capture view displays video within its bounds.

### Configuring the delegate

- [`delegate`](avcaptureview/delegate.md) — The capture view’s delegate object.
- [`AVCaptureViewDelegate`](avcaptureviewdelegate.md) — The protocol that defines the methods you can implement to respond to capture view events.

### Recording media

- [`fileOutput`](avcaptureview/fileoutput.md) — The capture file output used to record media data.

## Relationships

### Inherits From

- [`NSView`](../appkit/nsview.md) — The infrastructure for drawing, printing, and handling events in an app.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSAccessibilityElementProtocol`](../appkit/nsaccessibilityelementprotocol.md) — A role-based protocol that declares the minimum interface necessary to interact with an assistive app.
- [`NSAccessibilityProtocol`](../appkit/nsaccessibilityprotocol.md) — The complete list of properties and methods for accessible elements.
- [`NSAnimatablePropertyContainer`](../appkit/nsanimatablepropertycontainer.md) — A set of methods that defines a way to add animation to an existing class with a minimum of API impact.
- [`NSAppearanceCustomization`](../appkit/nsappearancecustomization.md) — A set of methods for getting and setting the appearance attributes of a view.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSDraggingDestination`](../appkit/nsdraggingdestination.md) — A set of methods that the destination object (or recipient) of a dragged image must implement.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSStandardKeyBindingResponding`](../appkit/nsstandardkeybindingresponding.md) — Methods that responder subclasses implement to support key binding commands, such as inserting tabs and newlines, or moving the insertion point.
- [`NSTouchBarProvider`](../appkit/nstouchbarprovider.md) — A protocol that an object adopts to create a bar object in your app.
- [`NSUserActivityRestoring`](../appkit/nsuseractivityrestoring.md) — A protocol that marks classes to restore the state of your app to continue a user activity.
- [`NSUserInterfaceItemIdentification`](../appkit/nsuserinterfaceitemidentification.md) — A set of methods used to associate a unique identifier with objects in your user interface.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Capture views

- [`AVCaptureViewDelegate`](avcaptureviewdelegate.md) — The protocol that defines the methods you can implement to respond to capture view events.
