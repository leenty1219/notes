---
title: "CADisplayLink"
path: /documentation/quartzcore/cadisplaylink
url: https://developer.apple.com/documentation/quartzcore/cadisplaylink
kind: class
module: Core Animation
platforms: "iOS 3.1+, iPadOS 3.1+, Mac Catalyst 13.1+, macOS 14.0+, tvOS 9.0+, visionOS 1.0+"
---

# CADisplayLink

*Class*

A timer object that allows your app to synchronize its drawing to the refresh rate of the display.

**Availability:** iOS 3.1+, iPadOS 3.1+, Mac Catalyst 13.1+, macOS 14.0+, tvOS 9.0+, visionOS 1.0+

```swift
class CADisplayLink
```

## Mentioned in

- [Optimizing iPhone and iPad apps to support ProMotion displays](optimizing-iphone-and-ipad-apps-to-support-promotion-displays.md)

## Overview

Your app initializes a new display link by providing a target object and a selector to call when the system updates the screen. To synchronize your display loop with the display, your application adds it to a run loop using the [`add(to:forMode:)`](cadisplaylink/add(to_formode_)~61307b.md) method.

Once you associate the display link with a run loop, the system calls the selector on the target when the screen’s contents need to update. The target can read the display link’s [`timestamp`](cadisplaylink/timestamp.md) property to retrieve the time the system displayed the previous frame. For example, an app that displays movies might use `timestamp` to calculate which video frame to display next. An app that performs its own animations might use `timestamp` to determine where and how visible objects appear in the upcoming frame.

The [`duration`](cadisplaylink/duration.md) property provides the amount of time between frames at the [`maximumFramesPerSecond`](../uikit/uiscreen/maximumframespersecond.md). To calculate the actual frame duration, use [`targetTimestamp`](cadisplaylink/targettimestamp.md) - [`timestamp`](cadisplaylink/timestamp.md). You can use this value in your app to calculate the frame rate of the display, the approximate time the system displays the next frame, and to adjust the drawing behavior so that the next frame is ready in time to display.

Your app can disable notifications by setting [`isPaused`](cadisplaylink/ispaused.md) to `true`. Also, if your app can’t provide frames in the time the system provides, you may want to choose a slower frame rate. An app with a slower but consistent frame rate appears smoother to the user than an app that skips frames. You can define the number of frames per second by setting [`preferredFramesPerSecond`](cadisplaylink/preferredframespersecond.md).

When your app finishes with a display link, call [`invalidate()`](cadisplaylink/invalidate().md) to remove it from all run loops and to disassociate it from the target.

The code listing below shows how to create a display link and add it to the current run loop. The display link invokes the step function, which prints the target timestamp with each screen update.

**Swift**

```swift
func createDisplayLink() {
    let displaylink = CADisplayLink(target: self,
                                    selector: #selector(step))
    
    displaylink.add(to: .current,
                    forMode: .defaultRunLoopMode)
}
     
func step(displaylink: CADisplayLink) {
    print(displaylink.targetTimestamp)
}
```

**Objective-C**

```objc
- (void)createDisplayLink {
    CADisplayLink *displayLink = [CADisplayLink displayLinkWithTarget:self
                                                             selector:@selector(step:)];
    [displayLink addToRunLoop:[NSRunLoop currentRunLoop]
                      forMode:NSRunLoopCommonModes];
}

- (void)step:(CADisplayLink *)sender {
    NSLog(@"%f", sender.targetTimestamp);
}
```

You shouldn’t subclass [`CADisplayLink`](cadisplaylink.md).

### Preferred and Actual Frame Rates

You control a display link’s frame rate (the number of times the system calls the selector of its target, per second) by setting [`preferredFramesPerSecond`](cadisplaylink/preferredframespersecond.md). However, the actual frames per second may differ from the preferred value you set; actual frame rates are always a factor of the maximum refresh rate of the device. For example, if your device’s maximum refresh rate is 60 frames per second (defined by [`maximumFramesPerSecond`](../uikit/uiscreen/maximumframespersecond.md)), actual frame rates include 15, 20, 30, and 60 frames per second. If you set a display link’s preferred frame rate to a value higher than the maximum, the actual frame rate is the maximum.

In iOS 15, frame rate availability can change due to the system factoring in the system policy and user preference — including Low Power Mode, critical thermal state, and accessibility settings.

The system rounds, to the nearest factor, preferred frame rates that aren’t a divisor of the maximum frame rate. For example, setting a preferred frame rate to either 26 or 35 frames per second on a device with a maximum refresh rate of 60 frames per second yields an actual frame rate of 30 times per second.

The code listing below shows how to calculate the actual frame rate by dividing 1 by your display link’s [`timestamp`](cadisplaylink/timestamp.md) subtracted from its [`targetTimestamp`](cadisplaylink/targettimestamp.md).

**Swift**

```swift
// Calculate the actual frame rate.
let actualFramesPerSecond = 1 / (displaylink.targetTimestamp - displaylink.timestamp)
```

**Objective-C**

```objc
// Calculate the actual frame rate.
double actualFramesPerSecond = 1 / (displaylink.targetTimestamp - displaylink.timestamp);
```

> **Note**
>
>  If your app needs more control over refresh rate to ensure smooth rendering of frames, use [`CAMetalDisplayLink`](cametaldisplaylink.md) and the information from [`CAMetalLayer`](cametallayer.md) instances to render frames.

## Topics

### Creating a Display Link

- [`init(target:selector:)`](cadisplaylink/init(target_selector_)~bc1e3b.md) — Creates a display link for a target that calls its selector.

### Configuring a Display Link

- [`duration`](cadisplaylink/duration.md) — The time interval between screen refresh updates.
- [`preferredFrameRateRange`](cadisplaylink/preferredframeraterange.md) — A range of frequencies your app allows for frame updates, affecting how often the system invokes your delegate’s callback.
- [`preferredFramesPerSecond`](cadisplaylink/preferredframespersecond.md) — A frequency your app prefers for frame updates, affecting how often the system invokes your delegate’s callback. *(deprecated)*
- [`isPaused`](cadisplaylink/ispaused.md) — A Boolean value that indicates whether the system suspends the display link’s notifications to the target.
- [`timestamp`](cadisplaylink/timestamp.md) — The time interval that represents when the last frame displayed.
- [`targetTimestamp`](cadisplaylink/targettimestamp.md) — The time interval that represents when the next frame displays.
- [`frameInterval`](cadisplaylink/frameinterval.md) — The number of frames that must pass before the display link notifies the target again. *(deprecated)*

### Scheduling a Display Link to Send Notifications

- [`add(to:forMode:)`](cadisplaylink/add(to_formode_)~61307b.md) — Registers the display link with a run loop.
- [`remove(from:forMode:)`](cadisplaylink/remove(from_formode_)~0223a3.md) — Removes the display link from the run loop for the given mode.
- [`invalidate()`](cadisplaylink/invalidate().md) — Removes the display link from all run loop modes.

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

### Related Documentation

- [Presenting content on a connected display](../uikit/presenting-content-on-a-connected-display.md) — Fill connected displays with additional content from your app.

### Animation Timing

- [`CACurrentMediaTime()`](cacurrentmediatime().md) — Returns the current absolute time, in seconds.
- [`CAMediaTimingFunction`](camediatimingfunction.md) — A function that defines the pacing of an animation as a timing curve.
- [`CAMediaTiming`](camediatiming.md) — Methods that model a hierarchical timing system, allowing objects to map time between their parent and local time.
- [`CAMetalDisplayLink`](cametaldisplaylink.md) — A class your Metal app uses to register for callbacks to synchronize its animations for a display.
- [`CAMetalDisplayLink.Update`](cametaldisplaylink/update.md) — Stores information about a single update from a Metal display link instance.
- [`CAMetalDisplayLinkDelegate`](cametaldisplaylinkdelegate.md) — A protocol your app implements to respond to callbacks from Core Animation for a Metal display link.
