---
title: "AVInputPickerInteraction"
path: /documentation/avkit/avinputpickerinteraction
url: https://developer.apple.com/documentation/avkit/avinputpickerinteraction
kind: class
module: AVKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# AVInputPickerInteraction

*Class*

An object that presents the system’s audio input picker so people can choose which microphone to use for recording audio.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
@MainActor class AVInputPickerInteraction
```

## Overview

People expect the microphone they chose to be the one your app records with. Add an input picker interaction to a view, and your app presents the same picker the system uses, listing the audio inputs available at that moment.

Create an interaction with [`init(audioSession:)`](avinputpickerinteraction/init(audiosession_)~381182.md) to pick inputs for a specific audio session, or with [`init()`](avinputpickerinteraction/init().md) to use the shared session. Pass a session that records, or that you switch to recording, because a session in any other mode produces an empty list of inputs. Add the interaction to a view the way you add any [`UIInteraction`](../uikit/uiinteraction.md), then call [`present()`](avinputpickerinteraction/present().md) from the control that offers input selection. Call [`dismiss()`](avinputpickerinteraction/dismiss().md) to take the picker away, and read [`isPresented`](avinputpickerinteraction/ispresented.md) to find out whether it’s onscreen.

Set [`delegate`](avinputpickerinteraction/delegate-swift.property.md) to a [`AVInputPickerInteraction.Delegate`](avinputpickerinteraction/delegate-swift.protocol.md) to learn when the picker begins and finishes presenting, and when it begins and finishes dismissing. The interaction reports those transitions around its own presentation, so an app that dims its interface while someone chooses an input has a place to do that work.

## Topics

### Creating an input picker

- [`init()`](avinputpickerinteraction/init().md) — Creates a new instance of AVInputPickerController using a default sharedInstance from `AVAudioSession`.
- [`init(audioSession:)`](avinputpickerinteraction/init(audiosession_)~381182.md) — Creates a new instance of AVInputPickerInteraction using a specific `AVAudioSession`.

### Managing presentation

- [`isPresented`](avinputpickerinteraction/ispresented.md) — A Boolean value that indicates whether the picker is currently visible.
- [`present()`](avinputpickerinteraction/present().md) — Presents the input picker.
- [`dismiss()`](avinputpickerinteraction/dismiss().md) — Dismisses the input picker.

### Setting the delegate

- [`delegate`](avinputpickerinteraction/delegate-swift.property.md) — The input picker view’s delegate.
- [`AVInputPickerInteraction.Delegate`](avinputpickerinteraction/delegate-swift.protocol.md) — The `AVInputPickerInteractionDelegate` protocol defines methods you use to receive notifications about transitions in an `AVInputPickerInteraction` object.

### Accessing the audio session

- [`audioSession`](avinputpickerinteraction/audiosession.md) — The audio session for the picker.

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
