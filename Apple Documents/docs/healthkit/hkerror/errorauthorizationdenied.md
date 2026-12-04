---
title: "errorAuthorizationDenied"
path: /documentation/healthkit/hkerror/errorauthorizationdenied
url: https://developer.apple.com/documentation/healthkit/hkerror/errorauthorizationdenied
kind: property
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# errorAuthorizationDenied

*Type Property*

The user hasn’t given the app permission to save data.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var errorAuthorizationDenied: HKError.Code { get }
```

## Discussion

This error occurs only when your app attempts to save data. If your app isn’t authorized to query data, it receives only the data that the app has saved into HealthKit. For more information, see [Setting up HealthKit](../setting-up-healthkit.md).

## See Also

### Accessing errors

- [`HKError.Code`](code.md) — Error codes returned by HealthKit.
- [`noError`](noerror.md) — No error occurred.
- [`errorHealthDataUnavailable`](errorhealthdataunavailable.md) — The user accessed HealthKit on an unsupported device.
- [`errorHealthDataRestricted`](errorhealthdatarestricted.md) — A Mobile Device Management (MDM) profile restricts the use of HealthKit on this device.
- [`errorInvalidArgument`](errorinvalidargument.md) — The app passed an invalid argument to the HealthKit API.
- [`errorAuthorizationNotDetermined`](errorauthorizationnotdetermined.md) — The app hasn’t yet asked the user for the authorization required to complete the task.
- [`errorRequiredAuthorizationDenied`](errorrequiredauthorizationdenied.md) — The user hasn’t granted the application authorization to access all the required clinical record types.
- [`errorDatabaseInaccessible`](errordatabaseinaccessible.md) — The HealthKit data is unavailable because it’s protected and the device is locked.
- [`errorUserCanceled`](errorusercanceled.md) — The user canceled the operation.
- [`errorAnotherWorkoutSessionStarted`](erroranotherworkoutsessionstarted.md) — Another app started a workout session.
- [`errorUserExitedWorkoutSession`](erroruserexitedworkoutsession.md) — The user exited your application while a workout session was running.
- [`errorNoData`](errornodata.md) — Data is unavailable for the requested query and predicate.
