---
title: "supportsHealthRecords()"
path: /documentation/healthkit/hkhealthstore/supportshealthrecords()
url: https://developer.apple.com/documentation/healthkit/hkhealthstore/supportshealthrecords()
kind: method
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+"
---

# supportsHealthRecords()

*Instance Method*

Returns a Boolean value that indicates whether the current device supports clinical records.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+

```swift
func supportsHealthRecords() -> Bool
```

## Discussion

This method returns [`true`](../../swift/true.md) if the device is set to a locale where clinical records are supported, or if the user already has clinical records downloaded to their HealthKit store. Otherwise, it returns [`false`](../../swift/false.md).

This method lets users switch their locale without losing their health records.

## See Also

### Accessing HealthKit

- [`authorizationStatus(for:)`](authorizationstatus(for_)~3243b9.md) — Returns the app’s authorization status for sharing the specified data type.
- [`HKAuthorizationStatus`](../hkauthorizationstatus.md) — Constants indicating the authorization status for a particular data type.
- [`getRequestStatusForAuthorization(toShare:read:completion:)`](getrequeststatusforauthorization(toshare_read_completion_)~c81b1d.md) — Indicates whether the system presents the user with a permission sheet if your app requests authorization for the provided types.
- [`HKAuthorizationRequestStatus`](../hkauthorizationrequeststatus.md) — Values that indicate whether your app needs to request authorization from the user.
- [`isHealthDataAvailable()`](ishealthdataavailable().md) — Returns a Boolean value that indicates whether HealthKit is available on this device.
- [`requestAuthorization(toShare:read:completion:)`](requestauthorization(toshare_read_completion_)~459cf3.md) — Requests permission to save and read the specified data types.
- [`requestAuthorization(toShare:read:)`](requestauthorization(toshare_read_)~7d20e3.md) — Asynchronously requests permission to save and read the specified data types.
- [`requestPerObjectReadAuthorization(for:predicate:completion:)`](requestperobjectreadauthorization(for_predicate_completion_)~08d84a.md) — Asynchronously requests permission to read a data type that requires per-object authorization (such as vision prescriptions).
- [`handleAuthorizationForExtension(completion:)`](handleauthorizationforextension(completion_)~4722c6.md) — Requests permission to save and read the data types specified by an extension.
- [`authorizationViewControllerPresenter`](authorizationviewcontrollerpresenter.md) — The view controller that presents HealthKit authorization sheets.
- [`getEarliestAuthorizedSampleDate(for:completion:)`](getearliestauthorizedsampledate(for_completion_)~b9cc13.md) — Returns the earliest date that the person permits your app to read samples for the given data types.
- [`earliestPermittedSampleDate()`](earliestpermittedsampledate().md) — Returns the earliest date that the framework permits your app to save or read samples.
