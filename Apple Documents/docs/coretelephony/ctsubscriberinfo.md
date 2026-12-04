---
title: "CTSubscriberInfo"
path: /documentation/coretelephony/ctsubscriberinfo
url: https://developer.apple.com/documentation/coretelephony/ctsubscriberinfo
kind: class
module: Core Telephony
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 6.0+"
---

# CTSubscriberInfo

*Class*

An object that provides an array of cellular network subscribers.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 6.0+

```swift
class CTSubscriberInfo
```

## Overview

Use the [`CTSubscriber`](ctsubscriber.md) instances provided by this class to identify individual subscribers by their [`carrierToken`](ctsubscriber/carriertoken.md) or [`identifier`](ctsubscriber/identifier.md) properties.

## Topics

### Getting Subscriber Information

- [`subscribers()`](ctsubscriberinfo/subscribers().md) — Returns the cellular network subscribers.
- [`subscriber()`](ctsubscriberinfo/subscriber().md) — Returns the cellular network subscribers. *(deprecated)*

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

### Subscriber information

- [`CTSubscriber`](ctsubscriber.md) — A cellular network subscriber.
- [`CTSubscriberDelegate`](ctsubscriberdelegate.md) — A protocol to handle changes to subscriber information.
