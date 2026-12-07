---
title: "update(_:completionHandler:)"
path: /documentation/coretelephony/ctcellularplanprovisioning/update(_:completionhandler:)
url: https://developer.apple.com/documentation/coretelephony/ctcellularplanprovisioning/update(_:completionhandler:)
kind: method
module: Core Telephony
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# update(_:completionHandler:)

*Instance Method*

Updates the capability and region availability for an eSIM.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
func update(_ properties: CTCellularPlanProperties, completionHandler: @escaping @Sendable ((any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
func update(_ properties: CTCellularPlanProperties) async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst*

## Parameters

- `properties`: A required parameter where you specify the eSIM’s [`associatedIccid`](../ctcellularplanproperties/associatediccid.md), [`simCapability`](../ctcellularplanproperties/simcapability.md) and [`supportedRegionCodes`](../ctcellularplanproperties/supportedregioncodes-yhu5.md). If missing, an error is returned. You are allowed to provide an empty list for `supportedRegionCodes`.
- `completionHandler`: A completion handler that executes after processing the request. The parameter passed to the completion handler indicates whether the request succeeded, failed, or ended in an unknown state.

## Overview

When you can’t call [`addPlan(request:properties:completionHandler:)`](addplan(request_properties_completionhandler_)~3cf18b.md) because a person installs your SIM with a QR Code, a universal link, or a physical SIM, use this method to issue eSIM property information for a particular eSIM before provisioning begins. Use the `associatedIccid` so that the system can match the future install with your provided property information.

You can also use this method to update information on an ICCID that already exists on the device. After matching the `associatedICCID`, the system updates the eSIM with the information you provide.
