---
title: "CTCellularPlanProvisioningAddPlanResult"
path: /documentation/coretelephony/ctcellularplanprovisioningaddplanresult
url: https://developer.apple.com/documentation/coretelephony/ctcellularplanprovisioningaddplanresult
kind: enum
module: Core Telephony
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.10+"
---

# CTCellularPlanProvisioningAddPlanResult

*Enumeration*

The result from attempting to provision an eSIM.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.10+

```swift
enum CTCellularPlanProvisioningAddPlanResult
```

## Topics

### Results

- [`CTCellularPlanProvisioningAddPlanResult.fail`](ctcellularplanprovisioningaddplanresult/fail.md) — The requested eSIM provisioning failed.
- [`CTCellularPlanProvisioningAddPlanResult.success`](ctcellularplanprovisioningaddplanresult/success.md) — The requested eSIM provisioning succeeded.
- [`CTCellularPlanProvisioningAddPlanResult.unknown`](ctcellularplanprovisioningaddplanresult/unknown.md) — The result of the requested eSIM provisioning is unknown.
- [`CTCellularPlanProvisioningAddPlanResult.cancel`](ctcellularplanprovisioningaddplanresult/cancel.md)

### Initializers

- [`init(rawValue:)`](ctcellularplanprovisioningaddplanresult/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Provisioning an eSIM

- [`supportsCellularPlan()`](ctcellularplanprovisioning/supportscellularplan().md) — Returns whether the device and your app meet eSIM provisioning requirements.
- [`supportsEmbeddedSIM`](ctcellularplanprovisioning/supportsembeddedsim.md) — A Boolean value that indicates whether the device has hardware eSIM support.
- [`addPlan(request:properties:completionHandler:)`](ctcellularplanprovisioning/addplan(request_properties_completionhandler_)~3cf18b.md) — Starts the provisioning process with optional properties for the specified eSIM.
- [`addPlan(with:completionHandler:)`](ctcellularplanprovisioning/addplan(with_completionhandler_)~c17bf3.md) — Starts the provisioning process for a specified eSIM.
