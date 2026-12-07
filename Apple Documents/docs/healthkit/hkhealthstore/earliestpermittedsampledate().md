---
title: "earliestPermittedSampleDate()"
path: /documentation/healthkit/hkhealthstore/earliestpermittedsampledate()
url: https://developer.apple.com/documentation/healthkit/hkhealthstore/earliestpermittedsampledate()
kind: method
module: HealthKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# earliestPermittedSampleDate()

*Instance Method*

Returns the earliest date that the framework permits your app to save or read samples.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
func earliestPermittedSampleDate() -> Date
```

## Return Value

The earliest date that samples can use. HealthKit doesn’t allow saving or querying samples prior to this date.

## Mentioned in

- [About the HealthKit framework](../about-the-healthkit-framework.md)

## Discussion

Attempts to save samples earlier than this date fail with an [`HKError.Code.errorInvalidArgument`](../hkerror/code/errorinvalidargument.md) error. Attempts to query samples before this date return samples after this date.

This date is a systemwide platform constraint that applies equally to all apps. It isn’t related to what the person chooses to share with your app. To determine whether the person grants your app a limited portion of their health history, use [`getEarliestAuthorizedSampleDate(for:completion:)`](getearliestauthorizedsampledate(for_completion_)~b9cc13.md).

## See Also

### Accessing HealthKit

- [`authorizationStatus(for:)`](authorizationstatus(for_)~3243b9.md) — Returns the app’s authorization status for sharing the specified data type.
- [`HKAuthorizationStatus`](../hkauthorizationstatus.md) — Constants indicating the authorization status for a particular data type.
- [`getRequestStatusForAuthorization(toShare:read:completion:)`](getrequeststatusforauthorization(toshare_read_completion_)~c81b1d.md) — Indicates whether the system presents the user with a permission sheet if your app requests authorization for the provided types.
- [`HKAuthorizationRequestStatus`](../hkauthorizationrequeststatus.md) — Values that indicate whether your app needs to request authorization from the user.
- [`isHealthDataAvailable()`](ishealthdataavailable().md) — Returns a Boolean value that indicates whether HealthKit is available on this device.
- [`supportsHealthRecords()`](supportshealthrecords().md) — Returns a Boolean value that indicates whether the current device supports clinical records.
- [`requestAuthorization(toShare:read:completion:)`](requestauthorization(toshare_read_completion_)~459cf3.md) — Requests permission to save and read the specified data types.
- [`requestAuthorization(toShare:read:)`](requestauthorization(toshare_read_)~7d20e3.md) — Asynchronously requests permission to save and read the specified data types.
- [`requestPerObjectReadAuthorization(for:predicate:completion:)`](requestperobjectreadauthorization(for_predicate_completion_)~08d84a.md) — Asynchronously requests permission to read a data type that requires per-object authorization (such as vision prescriptions).
- [`handleAuthorizationForExtension(completion:)`](handleauthorizationforextension(completion_)~4722c6.md) — Requests permission to save and read the data types specified by an extension.
- [`authorizationViewControllerPresenter`](authorizationviewcontrollerpresenter.md) — The view controller that presents HealthKit authorization sheets.
- [`getEarliestAuthorizedSampleDate(for:completion:)`](getearliestauthorizedsampledate(for_completion_)~b9cc13.md) — Returns the earliest date that the person permits your app to read samples for the given data types.
