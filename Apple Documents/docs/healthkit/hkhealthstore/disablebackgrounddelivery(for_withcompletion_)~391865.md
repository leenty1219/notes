---
title: "disableBackgroundDelivery(for:withCompletion:)"
path: /documentation/healthkit/hkhealthstore/disablebackgrounddelivery(for:withcompletion:)
url: https://developer.apple.com/documentation/healthkit/hkhealthstore/disablebackgrounddelivery(for:withcompletion:)
kind: method
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst 13.0+, macOS 13.0+, visionOS, watchOS 8.0+"
---

# disableBackgroundDelivery(for:withCompletion:)

*Instance Method*

Disables background deliveries of update notifications for the specified data type.

**Availability:** iOS, iPadOS, Mac Catalyst 13.0+, macOS 13.0+, visionOS, watchOS 8.0+

```swift
func disableBackgroundDelivery(for type: HKObjectType, withCompletion completion: @escaping @Sendable (Bool, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

```swift
func disableBackgroundDelivery(for type: HKObjectType) async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

## Parameters

- `type`: The type of data. This object can be any concrete subclass of the [`HKObjectType`](../hkobjecttype.md) class (any of the classes [`HKCharacteristicType`](../hkcharacteristictype.md) , [`HKQuantityType`](../hkquantitytype.md), [`HKCategoryType`](../hkcategorytype.md), [`HKWorkoutType`](../hkworkouttype.md) or [`HKCorrelationType`](../hkcorrelationtype.md)).
- `completion`: A block that this method calls as soon as the background delivery is disabled. This block is passed the following parameters:

  - **success**: A Boolean value. This parameter contains [`true`](../../swift/true.md) if the background delivery was successfully disabled; otherwise, [`false`](../../swift/false.md).
- **error**: An error object. If an error occurred, this object contains information about the error; otherwise, it is set to `nil`.

## Discussion

Call this method to prevent your app from receiving any additional update notifications about the specified data type while in the background. This method operates asynchronously. As soon as the background delivery is disabled, this method calls its completion handler on a background queue.

## See Also

### Related Documentation

- [`HKObserverQuery`](../hkobserverquery.md) — A long-running query that monitors the HealthKit store and updates your app when the HealthKit store saves or deletes a matching sample.

### Managing background delivery

- [`enableBackgroundDelivery(for:frequency:withCompletion:)`](enablebackgrounddelivery(for_frequency_withcompletion_)~f79bb2.md) — Enables the delivery of updates to an app running in the background.
- [`com.apple.developer.healthkit.background-delivery`](../../bundleresources/entitlements/com.apple.developer.healthkit.background-delivery.md) — A Boolean value that indicates whether observer queries receive updates while running in the background.
- [`HKUpdateFrequency`](../hkupdatefrequency.md) — Constants that determine how often the system launches your app in response to changes to HealthKit data.
- [`disableAllBackgroundDelivery(completion:)`](disableallbackgrounddelivery(completion_)~ea6b88.md) — Disables all background deliveries of update notifications.
