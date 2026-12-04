---
title: "addPlan(with:completionHandler:)"
path: /documentation/coretelephony/ctcellularplanprovisioning/addplan(with:completionhandler:)
url: https://developer.apple.com/documentation/coretelephony/ctcellularplanprovisioning/addplan(with:completionhandler:)
kind: method
module: Core Telephony
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+"
---

# addPlan(with:completionHandler:)

*Instance Method*

Starts the provisioning process for a specified eSIM.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+

```swift
func addPlan(with request: CTCellularPlanProvisioningRequest, completionHandler: @escaping @Sendable (CTCellularPlanProvisioningAddPlanResult) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
func addPlan(with request: CTCellularPlanProvisioningRequest) async -> CTCellularPlanProvisioningAddPlanResult
```
*Platforms: iOS, iPadOS, Mac Catalyst*

## Parameters

- `request`: A [`CTCellularPlanProvisioningRequest`](../ctcellularplanprovisioningrequest.md) that identifies the eSIM to download.
- `completionHandler`: A completion handler that executes after processing the request. The parameter passed to the completion handler indicates whether the request succeeded, failed, or ended in an unknown state.

## Discussion

Once your app calls this method, an iOS wizard guides the user through the process of installing and configuration an eSIM.

### Installing an eSIM in the Background

The user may send your app to the background prior to completing eSIM installation. To ensure your app has an opportunity to execute the completion handler and get the result of the installation, use [`beginBackgroundTask(expirationHandler:)`](../../uikit/uiapplication/beginbackgroundtask(expirationhandler_)~1562ac.md) to perform the eSIM installation as a background task.

## See Also

### Provisioning an eSIM

- [`supportsCellularPlan()`](supportscellularplan().md) — Returns whether the device and your app meet eSIM provisioning requirements.
- [`supportsEmbeddedSIM`](supportsembeddedsim.md) — A Boolean value that indicates whether the device has hardware eSIM support.
- [`addPlan(request:properties:completionHandler:)`](addplan(request_properties_completionhandler_)~3cf18b.md) — Starts the provisioning process with optional properties for the specified eSIM.
- [`CTCellularPlanProvisioningAddPlanResult`](../ctcellularplanprovisioningaddplanresult.md) — The result from attempting to provision an eSIM.
