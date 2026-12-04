---
title: "CTCellularPlanProvisioning"
path: /documentation/coretelephony/ctcellularplanprovisioning
url: https://developer.apple.com/documentation/coretelephony/ctcellularplanprovisioning
kind: class
module: Core Telephony
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+"
---

# CTCellularPlanProvisioning

*Class*

An object you use to download and install a carrier eSIM.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+

```swift
class CTCellularPlanProvisioning
```

## Overview

This class is only available to carrier apps with the [`com.apple.CommCenter.fine-grained`](../bundleresources/entitlements/com.apple.commcenter.fine-grained.md) entitlement, where the entitlement’s array of values includes `public-cellular-plan`.

## Topics

### Provisioning an eSIM

- [`supportsCellularPlan()`](ctcellularplanprovisioning/supportscellularplan().md) — Returns whether the device and your app meet eSIM provisioning requirements.
- [`supportsEmbeddedSIM`](ctcellularplanprovisioning/supportsembeddedsim.md) — A Boolean value that indicates whether the device has hardware eSIM support.
- [`addPlan(request:properties:completionHandler:)`](ctcellularplanprovisioning/addplan(request_properties_completionhandler_)~3cf18b.md) — Starts the provisioning process with optional properties for the specified eSIM.
- [`addPlan(with:completionHandler:)`](ctcellularplanprovisioning/addplan(with_completionhandler_)~c17bf3.md) — Starts the provisioning process for a specified eSIM.
- [`CTCellularPlanProvisioningAddPlanResult`](ctcellularplanprovisioningaddplanresult.md) — The result from attempting to provision an eSIM.

### Updating eSIM information

- [`update(_:completionHandler:)`](ctcellularplanprovisioning/update(__completionhandler_)~586d67.md) — Updates the capability and region availability for an eSIM.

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

### eSIM

- [`CTCellularPlanProvisioningRequest`](ctcellularplanprovisioningrequest.md) — A request specifying an eSIM to download and install.
- [`CTCellularPlanProperties`](ctcellularplanproperties.md) — An object you use for an eSIM.
- [`CTCellularPlanCapability`](ctcellularplancapability.md) — The type of cellular plan available for an eSIM.
