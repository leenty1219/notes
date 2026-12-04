---
title: "HKUpdateFrequency"
path: /documentation/healthkit/hkupdatefrequency
url: https://developer.apple.com/documentation/healthkit/hkupdatefrequency
kind: enum
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKUpdateFrequency

*Enumeration*

Constants that determine how often the system launches your app in response to changes to HealthKit data.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum HKUpdateFrequency
```

## Overview

For more information, see [`HKObserverQuery`](hkobserverquery.md).

## Topics

### Constants

- [`HKUpdateFrequency.immediate`](hkupdatefrequency/immediate.md) — The system launches your app every time it detects a change.
- [`HKUpdateFrequency.hourly`](hkupdatefrequency/hourly.md) — The system launches your app at most once an hour in response to changes.
- [`HKUpdateFrequency.daily`](hkupdatefrequency/daily.md) — The system launches your app at most once a day in response to changes.
- [`HKUpdateFrequency.weekly`](hkupdatefrequency/weekly.md) — The system launches your app at most once per week in response to changes.

### Initializers

- [`init(rawValue:)`](hkupdatefrequency/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Managing background delivery

- [`enableBackgroundDelivery(for:frequency:withCompletion:)`](hkhealthstore/enablebackgrounddelivery(for_frequency_withcompletion_)~f79bb2.md) — Enables the delivery of updates to an app running in the background.
- [`com.apple.developer.healthkit.background-delivery`](../bundleresources/entitlements/com.apple.developer.healthkit.background-delivery.md) — A Boolean value that indicates whether observer queries receive updates while running in the background.
- [`disableBackgroundDelivery(for:withCompletion:)`](hkhealthstore/disablebackgrounddelivery(for_withcompletion_)~391865.md) — Disables background deliveries of update notifications for the specified data type.
- [`disableAllBackgroundDelivery(completion:)`](hkhealthstore/disableallbackgrounddelivery(completion_)~ea6b88.md) — Disables all background deliveries of update notifications.
