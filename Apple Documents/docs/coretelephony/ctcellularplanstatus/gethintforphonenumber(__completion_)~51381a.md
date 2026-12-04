---
title: "getHintForPhoneNumber(_:completion:)"
path: /documentation/coretelephony/ctcellularplanstatus/gethintforphonenumber(_:completion:)
url: https://developer.apple.com/documentation/coretelephony/ctcellularplanstatus/gethintforphonenumber(_:completion:)
kind: method
module: Core Telephony
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# getHintForPhoneNumber(_:completion:)

*Type Method*

Provides an estimate of the system’s confidence of the existence of an active cellular plan for the device’s phone number.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
class func getHintForPhoneNumber(_ phoneNumber: String, completion completionHandler: @escaping @Sendable (CTCellularPlanStatusAvailability, CTCellularPlanStatusAvailabilityConfidence, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
class func hint(forPhoneNumber phoneNumber: String) async throws -> (CTCellularPlanStatusAvailability, CTCellularPlanStatusAvailabilityConfidence)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

## Parameters

- `phoneNumber`: A phone number in [ITU-T E.164 international format](https://www.itu.int/rec/T-REC-E.164) (for example, `+15550001234`).
- `completionHandler`: A closure the framework calls with the cellular plan availability, confidence level, and any error that occurs.

## Discussion

Upon completion, the [`CTCellularPlanStatusAvailability`](../ctcellularplanstatusavailability.md) instance in the handler indicates whether the device has a cellular plan for the given phone number and the framework’s confidence ([`CTCellularPlanStatusAvailabilityConfidence`](../ctcellularplanstatusavailabilityconfidence.md)) that the determination is true.

Only call this method after you receive an [`CTCellularPlanStatusAuthorization.authorized`](../ctcellularplanstatusauthorization/authorized.md) status from [`requestAuthorization(forPhoneNumber:completion:)`](requestauthorization(forphonenumber_completion_)~bf29b2.md) or [`getAuthorizationStatus(forPhoneNumber:completion:)`](getauthorizationstatus(forphonenumber_completion_)~913d22.md).

## See Also

### Getting a cellular plan status hint

- [`CTCellularPlanStatusAvailability`](../ctcellularplanstatusavailability.md) — Constants that indicate whether the device has a cellular plan for the given phone number.
- [`CTCellularPlanStatusAvailabilityConfidence`](../ctcellularplanstatusavailabilityconfidence.md) — Constants that indicate the system’s confidence that the device has a cellular plan for a given phone number.
