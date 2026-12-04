---
title: "init(title:identifier:)"
path: /documentation/eventkit/ekvirtualconferenceroomtypedescriptor/init(title:identifier:)
url: https://developer.apple.com/documentation/eventkit/ekvirtualconferenceroomtypedescriptor/init(title:identifier:)
kind: init
module: EventKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(title:identifier:)

*Initializer*

Creates an object that describes a location where a virtual conference takes place.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, visionOS 1.0+, watchOS 8.0+

```swift
init(title: String, identifier: EKVirtualConferenceRoomTypeIdentifier)
```

## Parameters

- `title`: The user-visible name of a room where virtual conferences take place, such as Personal Room or Team Room.
- `identifier`: A unique string you choose that identifies the room.

## Return Value

An object that describes a location where a virtual conference takes place.
