---
title: "disableAllBackgroundDelivery(completion:)"
path: /documentation/healthkit/hkhealthstore/disableallbackgrounddelivery(completion:)
url: https://developer.apple.com/documentation/healthkit/hkhealthstore/disableallbackgrounddelivery(completion:)
kind: method
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst 13.0+, macOS 13.0+, visionOS, watchOS 8.0+"
---

# disableAllBackgroundDelivery(completion:)

*Instance Method*

Disables all background deliveries of update notifications.

**Availability:** iOS, iPadOS, Mac Catalyst 13.0+, macOS 13.0+, visionOS, watchOS 8.0+

```swift
func disableAllBackgroundDelivery(completion: @escaping @Sendable (Bool, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

```swift
func disableAllBackgroundDelivery() async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

## Parameters

- `completion`: A block that this method calls as soon as the background deliveries are disabled. This block is passed the following parameters:

  - **success**: A Boolean value. This parameter contains [`true`](../../swift/true.md) if the background deliveries were successfully disabled; otherwise, [`false`](../../swift/false.md).
- **error**: An error object. If an error occurred, this object contains information about the error; otherwise, it is set to `nil`.

## Discussion

Call this method to prevent your app from receiving any additional update notifications while in the background. This method operates asynchronously. As soon as the background deliveries are disabled, this method calls its completion handler on a background queue.

## See Also

### Related Documentation

- [`HKObserverQuery`](../hkobserverquery.md) — A long-running query that monitors the HealthKit store and updates your app when the HealthKit store saves or deletes a matching sample.

### Managing background delivery

- [`enableBackgroundDelivery(for:frequency:withCompletion:)`](enablebackgrounddelivery(for_frequency_withcompletion_)~f79bb2.md) — Enables the delivery of updates to an app running in the background.
- [`com.apple.developer.healthkit.background-delivery`](../../bundleresources/entitlements/com.apple.developer.healthkit.background-delivery.md) — A Boolean value that indicates whether observer queries receive updates while running in the background.
- [`HKUpdateFrequency`](../hkupdatefrequency.md) — Constants that determine how often the system launches your app in response to changes to HealthKit data.
- [`disableBackgroundDelivery(for:withCompletion:)`](disablebackgrounddelivery(for_withcompletion_)~391865.md) — Disables background deliveries of update notifications for the specified data type.
