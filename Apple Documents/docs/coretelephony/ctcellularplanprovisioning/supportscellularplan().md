---
title: "supportsCellularPlan()"
path: /documentation/coretelephony/ctcellularplanprovisioning/supportscellularplan()
url: https://developer.apple.com/documentation/coretelephony/ctcellularplanprovisioning/supportscellularplan()
kind: method
module: Core Telephony
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+"
---

# supportsCellularPlan()

*Instance Method*

Returns whether the device and your app meet eSIM provisioning requirements.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+

```swift
func supportsCellularPlan() -> Bool
```

## Return Value

[`true`](../../swift/true.md) if all requirements are met; otherwise [`false`](../../swift/false.md).

## Discussion

This method returns [`true`](../../swift/true.md) when all of the following conditions are met:

- The device supports eSIM installation.
- The activation policy allows eSIM installation.
- Your app includes the [`com.apple.CommCenter.fine-grained`](../../bundleresources/entitlements/com.apple.commcenter.fine-grained.md) entitlement with `public-cellular-plan` in its array of values.

You can use this method to verify that your entitlement is properly configured. If you expect the device to support cellular plans but it returns [`false`](../../swift/false.md), check that you’ve added the required entitlement to your app and that its value array includes `public-cellular-plan`.

This method doesn’t check whether you have installed an eSIM. You can call this method at any time.

## See Also

### Provisioning an eSIM

- [`supportsEmbeddedSIM`](supportsembeddedsim.md) — A Boolean value that indicates whether the device has hardware eSIM support.
- [`addPlan(request:properties:completionHandler:)`](addplan(request_properties_completionhandler_)~3cf18b.md) — Starts the provisioning process with optional properties for the specified eSIM.
- [`addPlan(with:completionHandler:)`](addplan(with_completionhandler_)~c17bf3.md) — Starts the provisioning process for a specified eSIM.
- [`CTCellularPlanProvisioningAddPlanResult`](../ctcellularplanprovisioningaddplanresult.md) — The result from attempting to provision an eSIM.
