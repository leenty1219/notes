---
title: "CTCellularPlanProperties"
path: /documentation/coretelephony/ctcellularplanproperties
url: https://developer.apple.com/documentation/coretelephony/ctcellularplanproperties
kind: class
module: Core Telephony
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# CTCellularPlanProperties

*Class*

An object you use for an eSIM.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
class CTCellularPlanProperties
```

## Overview

Use `CTCellularPlanProperties` to set the capabilities of your eSIMs.

## Topics

### Getting the eSIM properties

- [`associatedIccid`](ctcellularplanproperties/associatediccid.md) — The integrated circuit card identifier (ICCID) that identifies a SIM.
- [`simCapability`](ctcellularplanproperties/simcapability.md) — The available type of cellular plan that your eSIM supports.
- [`supportedRegionCodes`](ctcellularplanproperties/supportedregioncodes-yhu5.md) — The available regions that your eSIM supports.
- [`CTCellularPlanProperties.lifecycle`](ctcellularplanproperties/lifecycle.md) — A type that contains lifecycle details for a time-limited cellular plan.
- [`lifecycleProperties`](ctcellularplanproperties/lifecycleproperties.md) — The lifecycle details for a time-limited cellular plan.

### Initializers

- [`init(coder:)`](ctcellularplanproperties/init(coder_)~4dd5ba.md)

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
- [`CTCellularPlanProvisioningRequest`](ctcellularplanprovisioningrequest.md) — A request specifying an eSIM to download and install.
- [`CTCellularPlanCapability`](ctcellularplancapability.md) — The type of cellular plan available for an eSIM.
