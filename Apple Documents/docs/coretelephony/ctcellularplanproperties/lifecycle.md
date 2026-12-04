---
title: "CTCellularPlanProperties.lifecycle"
path: /documentation/coretelephony/ctcellularplanproperties/lifecycle
url: https://developer.apple.com/documentation/coretelephony/ctcellularplanproperties/lifecycle
kind: class
module: Core Telephony
platforms: "iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+"
---

# CTCellularPlanProperties.lifecycle

*Class*

A type that contains lifecycle details for a time-limited cellular plan.

**Availability:** iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+

```swift
class lifecycle
```

## Overview

This type contains lifecycle details for a time-limited cellular plan, including information such as when the plan expires. The expiration date determines the installation experience and when the system deactivates the plan.

## Topics

### Specifying the expiration date

- [`expirationDate`](lifecycle/expirationdate.md) — The date when the time-limited cellular plan expires, specified with day-level granularity.

### Initializers

- [`init(coder:)`](lifecycle/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSObjectProtocol`](../../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Getting the eSIM properties

- [`associatedIccid`](associatediccid.md) — The integrated circuit card identifier (ICCID) that identifies a SIM.
- [`simCapability`](simcapability.md) — The available type of cellular plan that your eSIM supports.
- [`supportedRegionCodes`](supportedregioncodes-yhu5.md) — The available regions that your eSIM supports.
- [`lifecycleProperties`](lifecycleproperties.md) — The lifecycle details for a time-limited cellular plan.
