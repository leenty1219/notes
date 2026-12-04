---
title: "requestAuthorization(forPhoneNumber:completion:)"
path: /documentation/coretelephony/ctcellularplanstatus/requestauthorization(forphonenumber:completion:)
url: https://developer.apple.com/documentation/coretelephony/ctcellularplanstatus/requestauthorization(forphonenumber:completion:)
kind: method
module: Core Telephony
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# requestAuthorization(forPhoneNumber:completion:)

*Type Method*

Presents a prompt that asks the person to allow cellular plan checks for their phone number.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
class func requestAuthorization(forPhoneNumber phoneNumber: String, completion completionHandler: @escaping @Sendable (CTCellularPlanStatusAuthorization, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
class func requestAuthorization(forPhoneNumber phoneNumber: String) async throws -> CTCellularPlanStatusAuthorization
```
*Platforms: iOS, iPadOS, Mac Catalyst*

## Parameters

- `phoneNumber`: A phone number in [ITU-T E.164 international format](https://www.itu.int/rec/T-REC-E.164) (for example, `+15550001234`).
- `completionHandler`: A closure the framework calls with the authorization result and any error that occurs.

## Discussion

The completion handler receives a [`CTCellularPlanStatusAuthorization`](../ctcellularplanstatusauthorization.md) value in the following circumstances:

- **[`CTCellularPlanStatusAuthorization.authorized`](../ctcellularplanstatusauthorization/authorized.md)**: The person grants permission.
- **[`CTCellularPlanStatusAuthorization.notAuthorized`](../ctcellularplanstatusauthorization/notauthorized.md)**: The person denies permission.
- **[`CTCellularPlanStatusAuthorization.restricted`](../ctcellularplanstatusauthorization/restricted.md)**: Cellular plan checks aren’t available for the given number.

Only call [`getHintForPhoneNumber(_:completion:)`](gethintforphonenumber(__completion_)~51381a.md) after receiving an [`CTCellularPlanStatusAuthorization.authorized`](../ctcellularplanstatusauthorization/authorized.md) result.

## See Also

### Requesting phone number authorization

- [`CTCellularPlanStatusAuthorization`](../ctcellularplanstatusauthorization.md) — Constants that indicate the authorization status for accessing cellular plan information for a phone number.
