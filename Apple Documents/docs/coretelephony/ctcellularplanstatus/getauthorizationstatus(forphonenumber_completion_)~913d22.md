---
title: "getAuthorizationStatus(forPhoneNumber:completion:)"
path: /documentation/coretelephony/ctcellularplanstatus/getauthorizationstatus(forphonenumber:completion:)
url: https://developer.apple.com/documentation/coretelephony/ctcellularplanstatus/getauthorizationstatus(forphonenumber:completion:)
kind: method
module: Core Telephony
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# getAuthorizationStatus(forPhoneNumber:completion:)

*Type Method*

Returns the current authorization status for a phone number without presenting any UI.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
class func getAuthorizationStatus(forPhoneNumber phoneNumber: String, completion completionHandler: @escaping @Sendable (CTCellularPlanStatusAuthorization, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
class func authorizationStatus(forPhoneNumber phoneNumber: String) async throws -> CTCellularPlanStatusAuthorization
```
*Platforms: iOS, iPadOS, Mac Catalyst*

## Parameters

- `phoneNumber`: A phone number in [ITU-T E.164 international format](https://www.itu.int/rec/T-REC-E.164) (for example, `+15550001234`).
- `completionHandler`: A closure the framework calls with the current authorization status and any error that occurs.

## Discussion

Call this method before calling [`getHintForPhoneNumber(_:completion:)`](gethintforphonenumber(__completion_)~51381a.md) to check whether the person already approved your app’s request to check cellular plan status for their phone number.

The completion handler receives the same [`CTCellularPlanStatusAuthorization`](../ctcellularplanstatusauthorization.md) value as [`requestAuthorization(forPhoneNumber:completion:)`](requestauthorization(forphonenumber_completion_)~bf29b2.md), but without presenting UI.
