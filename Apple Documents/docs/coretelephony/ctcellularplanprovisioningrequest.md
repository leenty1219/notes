---
title: "CTCellularPlanProvisioningRequest"
path: /documentation/coretelephony/ctcellularplanprovisioningrequest
url: https://developer.apple.com/documentation/coretelephony/ctcellularplanprovisioningrequest
kind: class
module: Core Telephony
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+"
---

# CTCellularPlanProvisioningRequest

*Class*

A request specifying an eSIM to download and install.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+

```swift
class CTCellularPlanProvisioningRequest
```

## Overview

You must set the [`address`](ctcellularplanprovisioningrequest/address.md) property for the request to be valid. All other properties are optional.

This class is only available to carrier apps with suitable entitlements.

## Topics

### Specifying Request Properties

- [`address`](ctcellularplanprovisioningrequest/address.md) — The address of the carrier network’s eSIM server.
- [`confirmationCode`](ctcellularplanprovisioningrequest/confirmationcode.md) — The provisioning request’s confirmation code, provided by the network operator when initiating an eSIM download.
- [`eid`](ctcellularplanprovisioningrequest/eid.md) — The provisioning request’s eUICC identifier (EID).
- [`iccid`](ctcellularplanprovisioningrequest/iccid.md) — The provisioning request’s Integrated Circuit Card Identifier (ICCID).
- [`matchingID`](ctcellularplanprovisioningrequest/matchingid.md) — The provisioning request’s matching identifier (MatchingID).
- [`oid`](ctcellularplanprovisioningrequest/oid.md) — The provisioning request’s Object Identifier (OID).

### Initializers

- [`init(coder:)`](ctcellularplanprovisioningrequest/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### eSIM

- [`CTCellularPlanProvisioning`](ctcellularplanprovisioning.md) — An object you use to download and install a carrier eSIM.
- [`CTCellularPlanProperties`](ctcellularplanproperties.md) — An object you use for an eSIM.
- [`CTCellularPlanCapability`](ctcellularplancapability.md) — The type of cellular plan available for an eSIM.
