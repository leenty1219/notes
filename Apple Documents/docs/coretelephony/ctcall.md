---
title: "CTCall"
path: /documentation/coretelephony/ctcall
url: https://developer.apple.com/documentation/coretelephony/ctcall
kind: class
module: Core Telephony
platforms: "iOS 4.0+ (deprecated 10.0), iPadOS 4.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# CTCall

*Class*

An object used to identify a cellular call and determine its state.

**Availability:** iOS 4.0+ (deprecated 10.0), iPadOS 4.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1)

```swift
class CTCall
```

## Topics

### Obtaining Information About a Cellular Call

- [`callID`](ctcall/callid.md) — A unique identifier for the cellular call. *(deprecated)*
- [`callState`](ctcall/callstate.md) — The state of the cellular call. *(deprecated)*

### Getting Cellular Call State

- [Cellular Call States](cellular-call-states.md) — States of cellular calls; one of dialing, incoming, connected, or disconnected.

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

- [`CTCarrier`](ctcarrier.md) — Information about the user’s cellular service provider, such as its unique identifier and whether it allows VoIP calls on its network. *(deprecated)*
- [`CTCallCenter`](ctcallcenter.md) — An object that provides a list of current cellular calls, and provides the ability to respond to state changes for calls. *(deprecated)*
