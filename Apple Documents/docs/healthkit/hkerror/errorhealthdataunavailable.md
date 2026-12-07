---
title: "errorHealthDataUnavailable"
path: /documentation/healthkit/hkerror/errorhealthdataunavailable
url: https://developer.apple.com/documentation/healthkit/hkerror/errorhealthdataunavailable
kind: property
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# errorHealthDataUnavailable

*Type Property*

The user accessed HealthKit on an unsupported device.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var errorHealthDataUnavailable: HKError.Code { get }
```

## Discussion

Because iOS apps can run on devices that don’t support HealthKit (for example, on an iPad), always verify that the current device supports HealthKit by calling [`isHealthDataAvailable()`](../hkhealthstore/ishealthdataavailable().md) before calling any other HealthKit methods. If HealthKit isn’t available on the device, other HealthKit methods fail with an [`errorHealthDataUnavailable`](errorhealthdataunavailable.md) error.

## See Also

### Accessing errors

- [`HKError.Code`](code.md) — Error codes returned by HealthKit.
- [`noError`](noerror.md) — No error occurred.
- [`errorHealthDataRestricted`](errorhealthdatarestricted.md) — A Mobile Device Management (MDM) profile restricts the use of HealthKit on this device.
- [`errorInvalidArgument`](errorinvalidargument.md) — The app passed an invalid argument to the HealthKit API.
- [`errorAuthorizationDenied`](errorauthorizationdenied.md) — The user hasn’t given the app permission to save data.
- [`errorAuthorizationNotDetermined`](errorauthorizationnotdetermined.md) — The app hasn’t yet asked the user for the authorization required to complete the task.
- [`errorRequiredAuthorizationDenied`](errorrequiredauthorizationdenied.md) — The user hasn’t granted the application authorization to access all the required clinical record types.
- [`errorDatabaseInaccessible`](errordatabaseinaccessible.md) — The HealthKit data is unavailable because it’s protected and the device is locked.
- [`errorUserCanceled`](errorusercanceled.md) — The user canceled the operation.
- [`errorAnotherWorkoutSessionStarted`](erroranotherworkoutsessionstarted.md) — Another app started a workout session.
- [`errorUserExitedWorkoutSession`](erroruserexitedworkoutsession.md) — The user exited your application while a workout session was running.
- [`errorNoData`](errornodata.md) — Data is unavailable for the requested query and predicate.
