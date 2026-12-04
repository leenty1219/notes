---
title: "EKVirtualConferenceRoomTypeDescriptor"
path: /documentation/eventkit/ekvirtualconferenceroomtypedescriptor
url: https://developer.apple.com/documentation/eventkit/ekvirtualconferenceroomtypedescriptor
kind: class
module: EventKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, visionOS 1.0+, watchOS 8.0+"
---

# EKVirtualConferenceRoomTypeDescriptor

*Class*

Details about a room where virtual conferences take place.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, visionOS 1.0+, watchOS 8.0+

```swift
class EKVirtualConferenceRoomTypeDescriptor
```

## Overview

To present a list of rooms where a virtual conference takes place, your virtual conference provider creates one or more room type descriptors. Each descriptor contains a user-visible title and an identifier of your choosing. When users create events using one of the rooms you provide, EventKit calls [`fetchVirtualConference(identifier:completionHandler:)`](ekvirtualconferenceprovider/fetchvirtualconference(identifier_completionhandler_)~a81104.md) and passes the room’s identifier.

## Topics

### Creating Room Type Descriptors

- [`init(title:identifier:)`](ekvirtualconferenceroomtypedescriptor/init(title_identifier_)~5f11e0.md) — Creates an object that describes a location where a virtual conference takes place.

### Configuring Room Type Descriptors

- [`title`](ekvirtualconferenceroomtypedescriptor/title.md) — The user-visible name of a room where virtual conferences take place, such as Personal Room or Team Room.
- [`identifier`](ekvirtualconferenceroomtypedescriptor/identifier.md) — A unique string you choose that identifies the room.
- [`EKVirtualConferenceRoomTypeIdentifier`](ekvirtualconferenceroomtypeidentifier.md) — The type for a room type identifier.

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

### Virtual conferences

- [Implementing a virtual conference extension](implementing-a-virtual-conference-extension.md) — Support adding a virtual conference room to an event in Calendar.
- [`EKVirtualConferenceProvider`](ekvirtualconferenceprovider.md) — An object that associates virtual conferencing details with an event object in a user’s calendar.
- [`EKVirtualConferenceDescriptor`](ekvirtualconferencedescriptor.md) — Details about a virtual conference that uses a custom room type.
