---
title: "EKVirtualConferenceURLDescriptor"
path: /documentation/eventkit/ekvirtualconferenceurldescriptor
url: https://developer.apple.com/documentation/eventkit/ekvirtualconferenceurldescriptor
kind: class
module: EventKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, visionOS 1.0+, watchOS 8.0+"
---

# EKVirtualConferenceURLDescriptor

*Class*

Details about how users join a virtual conference, including a title and URL.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, visionOS 1.0+, watchOS 8.0+

```swift
class EKVirtualConferenceURLDescriptor
```

## Overview

To let users join a virtual conference, you provide one or more URL descriptor objects in the [`EKVirtualConferenceDescriptor`](ekvirtualconferencedescriptor.md) for the conference. Calendar uses the first URL descriptor as the preferred way for users to join a virtual conference and displays any additional links you provide in the virtual conference details.

## Topics

### Creating URL Descriptors

- [`init(title:url:)`](ekvirtualconferenceurldescriptor/init(title_url_)-8l9d9~fd8cb9.md) — Creates a URL descriptor with the given title and URL.

### Configuring URL Descriptors

- [`title`](ekvirtualconferenceurldescriptor/title.md) — The user-visible name of a room where virtual conferences take place, such as Personal Room or Team Room.
- [`url`](ekvirtualconferenceurldescriptor/url.md) — The URL that users open to join a virtual conference.

### Initializers

- [`init(title:URL:)`](ekvirtualconferenceurldescriptor/init(title_url_)-alzy~327d24.md)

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

### Configuring Virtual Conferences

- [`title`](ekvirtualconferencedescriptor/title.md) — The user-visible name of the virtual conference.
- [`urlDescriptors`](ekvirtualconferencedescriptor/urldescriptors.md) — An array that contains objects with details about where to join the virtual conference.
- [`conferenceDetails`](ekvirtualconferencedescriptor/conferencedetails.md) — Additional information about the conference that users may find helpful.
