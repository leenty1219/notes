---
title: "PKPushPayload"
path: /documentation/pushkit/pkpushpayload
url: https://developer.apple.com/documentation/pushkit/pkpushpayload
kind: class
module: PushKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+"
---

# PKPushPayload

*Class*

An object that contains information about a received PushKit notification.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+

```swift
class PKPushPayload
```

## Topics

### Payload Data

- [`dictionaryPayload`](pkpushpayload/dictionarypayload.md) — The contents of the received payload.
- [`type`](pkpushpayload/type.md) — The type value indicating how to interpret the payload.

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
