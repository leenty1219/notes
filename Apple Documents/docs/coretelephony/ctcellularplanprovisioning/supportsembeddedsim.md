---
title: "supportsEmbeddedSIM"
path: /documentation/coretelephony/ctcellularplanprovisioning/supportsembeddedsim
url: https://developer.apple.com/documentation/coretelephony/ctcellularplanprovisioning/supportsembeddedsim
kind: property
module: Core Telephony
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+"
---

# supportsEmbeddedSIM

*Instance Property*

A Boolean value that indicates whether the device has hardware eSIM support.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+

```swift
var supportsEmbeddedSIM: Bool { get }
```

## See Also

### Provisioning an eSIM

- [`supportsCellularPlan()`](supportscellularplan().md) — Returns whether the device and your app meet eSIM provisioning requirements.
- [`addPlan(request:properties:completionHandler:)`](addplan(request_properties_completionhandler_)~3cf18b.md) — Starts the provisioning process with optional properties for the specified eSIM.
- [`addPlan(with:completionHandler:)`](addplan(with_completionhandler_)~c17bf3.md) — Starts the provisioning process for a specified eSIM.
- [`CTCellularPlanProvisioningAddPlanResult`](../ctcellularplanprovisioningaddplanresult.md) — The result from attempting to provision an eSIM.
