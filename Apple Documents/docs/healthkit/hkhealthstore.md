---
title: "HKHealthStore"
path: /documentation/healthkit/hkhealthstore
url: https://developer.apple.com/documentation/healthkit/hkhealthstore
kind: class
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKHealthStore

*Class*

The access point for all data managed by HealthKit.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
class HKHealthStore
```

## Mentioned in

- [Executing Observer Queries](executing-observer-queries.md)
- [Reading data from HealthKit](reading-data-from-healthkit.md)

## Overview

Use a [`HKHealthStore`](hkhealthstore.md) object to request permission to share or read HealthKit data. People can grant your app full access to a data type, limited access restricted to a recent window of data, or no access at all. After requesting authorization, you can check the scope of your read access for specific data types before making queries. You can also use the HealthKit store to save new samples to the store, manage the samples that your app saves, and start, stop, and manage queries.

For more information, see [Setting up HealthKit](setting-up-healthkit.md).

## Topics

### Accessing HealthKit

- [`authorizationStatus(for:)`](hkhealthstore/authorizationstatus(for_)~3243b9.md) — Returns the app’s authorization status for sharing the specified data type.
- [`HKAuthorizationStatus`](hkauthorizationstatus.md) — Constants indicating the authorization status for a particular data type.
- [`getRequestStatusForAuthorization(toShare:read:completion:)`](hkhealthstore/getrequeststatusforauthorization(toshare_read_completion_)~c81b1d.md) — Indicates whether the system presents the user with a permission sheet if your app requests authorization for the provided types.
- [`HKAuthorizationRequestStatus`](hkauthorizationrequeststatus.md) — Values that indicate whether your app needs to request authorization from the user.
- [`isHealthDataAvailable()`](hkhealthstore/ishealthdataavailable().md) — Returns a Boolean value that indicates whether HealthKit is available on this device.
- [`supportsHealthRecords()`](hkhealthstore/supportshealthrecords().md) — Returns a Boolean value that indicates whether the current device supports clinical records.
- [`requestAuthorization(toShare:read:completion:)`](hkhealthstore/requestauthorization(toshare_read_completion_)~459cf3.md) — Requests permission to save and read the specified data types.
- [`requestAuthorization(toShare:read:)`](hkhealthstore/requestauthorization(toshare_read_)~7d20e3.md) — Asynchronously requests permission to save and read the specified data types.
- [`requestPerObjectReadAuthorization(for:predicate:completion:)`](hkhealthstore/requestperobjectreadauthorization(for_predicate_completion_)~08d84a.md) — Asynchronously requests permission to read a data type that requires per-object authorization (such as vision prescriptions).
- [`handleAuthorizationForExtension(completion:)`](hkhealthstore/handleauthorizationforextension(completion_)~4722c6.md) — Requests permission to save and read the data types specified by an extension.
- [`authorizationViewControllerPresenter`](hkhealthstore/authorizationviewcontrollerpresenter.md) — The view controller that presents HealthKit authorization sheets.
- [`getEarliestAuthorizedSampleDate(for:completion:)`](hkhealthstore/getearliestauthorizedsampledate(for_completion_)~b9cc13.md) — Returns the earliest date that the person permits your app to read samples for the given data types.
- [`earliestPermittedSampleDate()`](hkhealthstore/earliestpermittedsampledate().md) — Returns the earliest date that the framework permits your app to save or read samples.

### Querying HealthKit data

- [`execute(_:)`](hkhealthstore/execute(__)~155e94.md) — Starts executing the provided query.
- [`stop(_:)`](hkhealthstore/stop(__)~e11fc9.md) — Stops a long-running query.

### Reading characteristic data

- [`biologicalSex()`](hkhealthstore/biologicalsex().md) — Reads someone’s biological sex from the HealthKit store.
- [`bloodType()`](hkhealthstore/bloodtype().md) — Reads the user’s blood type from the HealthKit store.
- [`dateOfBirth()`](hkhealthstore/dateofbirth().md) — Reads the user’s date of birth from the HealthKit store as a date value. *(deprecated)*
- [`dateOfBirthComponents()`](hkhealthstore/dateofbirthcomponents().md) — Reads the user’s date of birth from the HealthKit store as date components.
- [`fitzpatrickSkinType()`](hkhealthstore/fitzpatrickskintype().md) — Reads the user’s Fitzpatrick Skin Type from the HealthKit store.
- [`wheelchairUse()`](hkhealthstore/wheelchairuse().md) — Reads the user’s wheelchair use from the HealthKit store.

### Working with HealthKit objects

- [`delete(_:withCompletion:)`](hkhealthstore/delete(__withcompletion_)-78l1m~aa44b7.md) — Deletes the specified object from the HealthKit store.
- [`delete(_:withCompletion:)`](hkhealthstore/delete(__withcompletion_)-17hzm~81ec49.md) — Deletes the specified objects from the HealthKit store.
- [`deleteObjects(of:predicate:withCompletion:)`](hkhealthstore/deleteobjects(of_predicate_withcompletion_)~ccd207.md) — Deletes objects saved by this application that match the provided type and predicate.
- [`save(_:withCompletion:)`](hkhealthstore/save(__withcompletion_)-6fmtg~136bd3.md) — Saves the provided object to the HealthKit store.
- [`save(_:withCompletion:)`](hkhealthstore/save(__withcompletion_)-47iwb~0f548d.md) — Saves an array of objects to the HealthKit store.

### Accessing the preferred units

- [`preferredUnits(for:completion:)`](hkhealthstore/preferredunits(for_completion_)~4a18ba.md) — Returns the user’s preferred units for the given quantity types.
- [`preferredWorkoutZoneConfiguration(for:)`](hkhealthstore/preferredworkoutzoneconfiguration(for_)~8f7272.md) — Returns a person’s preferred zone configuration for a quantity type.
- [`HKUserPreferencesDidChange`](../foundation/nsnotification/name-swift.struct/hkuserpreferencesdidchange.md) — Notifies observers whenever the user changes his or her preferred units.

### Managing background delivery

- [`enableBackgroundDelivery(for:frequency:withCompletion:)`](hkhealthstore/enablebackgrounddelivery(for_frequency_withcompletion_)~f79bb2.md) — Enables the delivery of updates to an app running in the background.
- [`com.apple.developer.healthkit.background-delivery`](../bundleresources/entitlements/com.apple.developer.healthkit.background-delivery.md) — A Boolean value that indicates whether observer queries receive updates while running in the background.
- [`HKUpdateFrequency`](hkupdatefrequency.md) — Constants that determine how often the system launches your app in response to changes to HealthKit data.
- [`disableBackgroundDelivery(for:withCompletion:)`](hkhealthstore/disablebackgrounddelivery(for_withcompletion_)~391865.md) — Disables background deliveries of update notifications for the specified data type.
- [`disableAllBackgroundDelivery(completion:)`](hkhealthstore/disableallbackgrounddelivery(completion_)~ea6b88.md) — Disables all background deliveries of update notifications.

### Managing workouts

- [`splitTotalEnergy(_:start:end:resultsHandler:)`](hkhealthstore/splittotalenergy(__start_end_resultshandler_)~7f26d0.md) — Calculates the active and resting energy burned based on the total energy burned over the given duration. *(deprecated)*
- [`recoverActiveWorkoutSession(completion:)`](hkhealthstore/recoveractiveworkoutsession(completion_)~a60071.md) — Recovers an active workout session.

### Managing workout sessions

- [`workoutSessionMirroringStartHandler`](hkhealthstore/workoutsessionmirroringstarthandler.md) — A block that the system calls when it starts a mirrored workout session.
- [`startWatchApp(with:completion:)`](hkhealthstore/startwatchapp(with_completion_)~2f7e24.md) — Launches or wakes the companion watchOS app to create a new workout session.
- [`pause(_:)`](hkhealthstore/pause(__)~e77368.md) — Pauses the provided workout session.
- [`resumeWorkoutSession(_:)`](hkhealthstore/resumeworkoutsession(__)~715330.md) — Resumes the provided workout session.

### Managing estimates

- [`recalibrateEstimates(sampleType:date:completion:)`](hkhealthstore/recalibrateestimates(sampletype_date_completion_)~14ad59.md) — Recalibrates the prediction algorithm used to calculate the specified sample type.

### Accessing the move mode

- [`activityMoveMode()`](hkhealthstore/activitymovemode().md) — Returns the activity move mode for the current user.
- [`HKUserPreferencesDidChange`](../foundation/nsnotification/name-swift.struct/hkuserpreferencesdidchange.md) — Notifies observers whenever the user changes his or her preferred units.

### Deprecated symbols

- [`add(_:to:completion:)`](hkhealthstore/add(__to_completion_)~14943b.md) — Associates the provided samples with the specified workout. *(deprecated)*
- [`start(_:)`](hkhealthstore/start(__)~b435bd.md) — Starts a workout session for the current app. *(deprecated)*
- [`end(_:)`](hkhealthstore/end(__)~e69d01.md) — Ends a workout session for the current app. *(deprecated)*

### Structures

- [`HKHealthStore.HKUserPreferencesDidChangeMessage`](hkhealthstore/hkuserpreferencesdidchangemessage.md)

### Instance Methods

- [`relateWorkoutEffortSample(_:with:activity:completion:)`](hkhealthstore/relateworkouteffortsample(__with_activity_completion_)~ea031e.md)
- [`unrelateWorkoutEffortSample(_:from:activity:completion:)`](hkhealthstore/unrelateworkouteffortsample(__from_activity_completion_)~5013cd.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Health data

- [Saving data to HealthKit](saving-data-to-healthkit.md) — Create and share HealthKit samples.
- [Reading data from HealthKit](reading-data-from-healthkit.md) — Use queries to request sample data from HealthKit.
- [Creating a Mobility Health App](creating-a-mobility-health-app.md) — Create a health app that allows a clinical care team to send and receive mobility data.
- [Data types](data-types.md) — Specify the kind of data used in HealthKit.
- [Samples](samples.md) — Create and save health and fitness samples.
- [Queries](queries.md) — Query health and fitness data.
- [Visualizing HealthKit State of Mind in visionOS](visualizing-healthkit-state-of-mind-in-visionos.md) — Incorporate HealthKit State of Mind into your app and visualize the data in visionOS.
- [Logging symptoms associated with a medication](logging-symptoms-associated-with-a-medication.md) — Fetch medications and dose events from the HealthKit store, and create symptom samples to associate with them.
