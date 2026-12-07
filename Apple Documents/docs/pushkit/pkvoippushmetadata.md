---
title: "PKVoIPPushMetadata"
path: /documentation/pushkit/pkvoippushmetadata
url: https://developer.apple.com/documentation/pushkit/pkvoippushmetadata
kind: class
module: PushKit
platforms: "iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, visionOS 26.4+, watchOS 26.4+"
---

# PKVoIPPushMetadata

*Class*

An object that contains metadata about a received PushKit VoIP notification.

**Availability:** iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, visionOS 26.4+, watchOS 26.4+

```swift
class PKVoIPPushMetadata
```

### Metadata

- [`mustReport`](pkvoippushmetadata/mustreport.md)

## Topics

### Instance Properties

- [`mustReport`](pkvoippushmetadata/mustreport.md) — A boolean indicating whether a VoIP app must report a call or live conversation in response to receiving this VoIP notification.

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
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
