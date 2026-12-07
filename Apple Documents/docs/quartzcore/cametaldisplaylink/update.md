---
title: "CAMetalDisplayLink.Update"
path: /documentation/quartzcore/cametaldisplaylink/update
url: https://developer.apple.com/documentation/quartzcore/cametaldisplaylink/update
kind: class
module: Core Animation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+"
---

# CAMetalDisplayLink.Update

*Class*

Stores information about a single update from a Metal display link instance.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+

```swift
class Update
```

## Topics

### Timing the Next Animation Frame

- [`targetPresentationTimestamp`](update/targetpresentationtimestamp.md) — The time the system estimates until the display of the next frame.

### Drawing the Next Frame

- [`targetTimestamp`](update/targettimestamp.md) — A deadline that indicates when your app needs to finish rendering to the drawable.
- [`drawable`](update/drawable.md) — The Metal drawable your app uses to render the next frame.

## Relationships

### Inherits From

- [`NSObject`](../../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Animation Timing

- [`CACurrentMediaTime()`](../cacurrentmediatime().md) — Returns the current absolute time, in seconds.
- [`CAMediaTimingFunction`](../camediatimingfunction.md) — A function that defines the pacing of an animation as a timing curve.
- [`CAMediaTiming`](../camediatiming.md) — Methods that model a hierarchical timing system, allowing objects to map time between their parent and local time.
- [`CADisplayLink`](../cadisplaylink.md) — A timer object that allows your app to synchronize its drawing to the refresh rate of the display.
- [`CAMetalDisplayLink`](../cametaldisplaylink.md) — A class your Metal app uses to register for callbacks to synchronize its animations for a display.
- [`CAMetalDisplayLinkDelegate`](../cametaldisplaylinkdelegate.md) — A protocol your app implements to respond to callbacks from Core Animation for a Metal display link.
