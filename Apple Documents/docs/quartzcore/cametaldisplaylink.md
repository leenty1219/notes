---
title: "CAMetalDisplayLink"
path: /documentation/quartzcore/cametaldisplaylink
url: https://developer.apple.com/documentation/quartzcore/cametaldisplaylink
kind: class
module: Core Animation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+"
---

# CAMetalDisplayLink

*Class*

A class your Metal app uses to register for callbacks to synchronize its animations for a display.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+

```swift
class CAMetalDisplayLink
```

## Overview

[`CAMetalDisplayLink`](cametaldisplaylink.md) instances are a specialized way to interact with variable-rate displays when you need more control over the timing window to render your app’s frames. Controlling the timing window and rendering delay for frames can help you achieve smoother frame rates and avoid visual artifacts.

> **Tip**
>
>  When working with less visually intensive apps or apps which don’t use Metal, use [`CADisplayLink`](cadisplaylink.md) to handle variable refresh rates.

Your app initializes a new Metal display link by providing a target [`CAMetalLayer`](cametallayer.md). Set this instance’s [`delegate`](cametaldisplaylink/delegate.md) property to an implementation that encodes the rendering work for Metal to perform. With a set delegate, synchronize the display with a run loop to perform rendering on by calling the [`add(to:forMode:)`](cametaldisplaylink/add(to_formode_)~61307b.md) method.

Once you associate the display link with a run loop, the system calls the delegate’s [`metalDisplayLink(_:needsUpdate:)`](cametaldisplaylinkdelegate/metaldisplaylink(__needsupdate_)~4680a2.md) method to request new frames. This method receives update requests based on the [`preferredFrameRateRange`](cametaldisplaylink/preferredframeraterange.md) and [`preferredFrameLatency`](cametaldisplaylink/preferredframelatency.md) of the display link. The system makes a best effort to make callbacks at appropriate times. Your app should complete any commits to the Metal device’s [`MTLCommandQueue`](../metal/mtlcommandqueue.md) for rendering the display layer before calling [`present()`](../metal/mtldrawable/present().md) on a drawable element.

Your app can disable notifications by setting [`isPaused`](cametaldisplaylink/ispaused.md) to `true`. When your app finishes with a display link, call [`invalidate()`](cametaldisplaylink/invalidate().md)to remove it from all run loops and the target.

## Topics

### Creating a Display Link

- [`init(metalLayer:)`](cametaldisplaylink/init(metallayer_)~0e9f12.md) — Creates a display link for Metal from a Core Animation layer.

### Configuring a Display Link

- [`preferredFrameRateRange`](cametaldisplaylink/preferredframeraterange.md) — A range of frequencies your app allows for frame updates, affecting how often the system invokes your delegate’s callback.
- [`preferredFrameLatency`](cametaldisplaylink/preferredframelatency.md) — The amount of time, in frames, your app requests to render a frame.
- [`delegate`](cametaldisplaylink/delegate.md) — An instance of a type your app implements that responds to the system’s callbacks.

### Registering for Callbacks

- [`add(to:forMode:)`](cametaldisplaylink/add(to_formode_)~61307b.md) — Registers the display link with a run loop.

### Pausing Callbacks

- [`isPaused`](cametaldisplaylink/ispaused.md) — A Boolean value that indicates whether the system suspends the display link’s notifications to the target.

### Deregistering for callbacks

- [`remove(from:forMode:)`](cametaldisplaylink/remove(from_formode_)~0223a3.md) — Removes a mode’s display link from a run loop.
- [`invalidate()`](cametaldisplaylink/invalidate().md) — Removes the display link from all run loops for all modes.

### Classes

- [`CAMetalDisplayLink.Update`](cametaldisplaylink/update.md) — Stores information about a single update from a Metal display link instance.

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

## See Also

### Animation Timing

- [`CACurrentMediaTime()`](cacurrentmediatime().md) — Returns the current absolute time, in seconds.
- [`CAMediaTimingFunction`](camediatimingfunction.md) — A function that defines the pacing of an animation as a timing curve.
- [`CAMediaTiming`](camediatiming.md) — Methods that model a hierarchical timing system, allowing objects to map time between their parent and local time.
- [`CADisplayLink`](cadisplaylink.md) — A timer object that allows your app to synchronize its drawing to the refresh rate of the display.
- [`CAMetalDisplayLink.Update`](cametaldisplaylink/update.md) — Stores information about a single update from a Metal display link instance.
- [`CAMetalDisplayLinkDelegate`](cametaldisplaylinkdelegate.md) — A protocol your app implements to respond to callbacks from Core Animation for a Metal display link.
