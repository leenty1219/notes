---
title: "CTSubscriber"
path: /documentation/coretelephony/ctsubscriber
url: https://developer.apple.com/documentation/coretelephony/ctsubscriber
kind: class
module: Core Telephony
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 7.0+"
---

# CTSubscriber

*Class*

A cellular network subscriber.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 7.0+

```swift
class CTSubscriber
```

## Topics

### Identifying the subscriber

- [`identifier`](ctsubscriber/identifier.md) — An implementation-defined identifier used to correlate this subscriber with information vended by other APIs.

### Working with a delegate

- [`delegate`](ctsubscriber/delegate.md) — A delegate that receives updates on the subscriber information.

### Managing the carrier token

- [`carrierToken`](ctsubscriber/carriertoken.md) — A data object containing authorization information about the subscriber.
- [`refreshCarrierToken()`](ctsubscriber/refreshcarriertoken().md) — Attempts to refresh the carrier token.
- [`CTSubscriberTokenRefreshed`](ctsubscribertokenrefreshed.md) — The name of the notification indicating that the carrier token is available. *(deprecated)*

### Detecting a SIM

- [`isSIMInserted`](ctsubscriber/issiminserted.md) — A Boolean property that indicates whether a SIM is present.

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

- [`CTSubscriberDelegate`](ctsubscriberdelegate.md) — A protocol to handle changes to subscriber information.
- [`CTSubscriberInfo`](ctsubscriberinfo.md) — An object that provides an array of cellular network subscribers.
