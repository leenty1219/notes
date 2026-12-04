---
title: "CTCarrier"
path: /documentation/coretelephony/ctcarrier
url: https://developer.apple.com/documentation/coretelephony/ctcarrier
kind: class
module: Core Telephony
platforms: "iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0)"
---

# CTCarrier

*Class*

Information about the user’s cellular service provider, such as its unique identifier and whether it allows VoIP calls on its network.

**Availability:** iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0)

```swift
class CTCarrier
```

## Topics

### Getting Information About the Cellular Service Provider

- [`allowsVOIP`](ctcarrier/allowsvoip.md) — Indicates if the carrier allows making VoIP calls on its network. *(deprecated)*
- [`carrierName`](ctcarrier/carriername.md) — The name of the user’s home cellular service provider. *(deprecated)*
- [`isoCountryCode`](ctcarrier/isocountrycode.md) — The ISO country code for the user’s cellular service provider. *(deprecated)*
- [`mobileCountryCode`](ctcarrier/mobilecountrycode.md) — The mobile country code (MCC) for the user’s cellular service provider. *(deprecated)*
- [`mobileNetworkCode`](ctcarrier/mobilenetworkcode.md) — The mobile network code for the user’s cellular service provider. *(deprecated)*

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

### Deprecated

- [`CTCall`](ctcall.md) — An object used to identify a cellular call and determine its state. *(deprecated)*
- [`CTCallCenter`](ctcallcenter.md) — An object that provides a list of current cellular calls, and provides the ability to respond to state changes for calls. *(deprecated)*
