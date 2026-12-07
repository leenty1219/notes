---
title: "CMFallDetectionEvent"
path: /documentation/coremotion/cmfalldetectionevent
url: https://developer.apple.com/documentation/coremotion/cmfalldetectionevent
kind: class
module: Core Motion
platforms: "watchOS 7.2+"
---

# CMFallDetectionEvent

*Class*

An object that contains data about a fall detection event.

**Availability:** watchOS 7.2+

```swift
class CMFallDetectionEvent
```

## Topics

### Accessing Fall Data

- [`resolution`](cmfalldetectionevent/resolution.md) — The event’s resolution.
- [`CMFallDetectionEvent.UserResolution`](cmfalldetectionevent/userresolution.md) — User resolutions for fall detection events.

### Getting the event date

- [`date`](cmfalldetectionevent/date.md) — The event’s time and date.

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

### Fall detection

- [`CMFallDetectionManager`](cmfalldetectionmanager.md) — An object for managing fall detection events.
- [`CMFallDetectionDelegate`](cmfalldetectiondelegate.md) — A delegate that receives information about fall detection events and authorization status changes.
- [`NSFallDetectionUsageDescription`](../bundleresources/information-property-list/nsfalldetectionusagedescription.md) — A message to the user that explains the app’s request for permission to access fall detection event data.
