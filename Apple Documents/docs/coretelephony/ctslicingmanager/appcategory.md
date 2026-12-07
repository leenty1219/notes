---
title: "CTSlicingManager.AppCategory"
path: /documentation/coretelephony/ctslicingmanager/appcategory
url: https://developer.apple.com/documentation/coretelephony/ctslicingmanager/appcategory
kind: enum
module: Core Telephony
platforms: "iOS 26.3+, iPadOS 26.3+, Mac Catalyst 26.3+"
---

# CTSlicingManager.AppCategory

*Enumeration*

App categories for network slicing.

**Availability:** iOS 26.3+, iPadOS 26.3+, Mac Catalyst 26.3+

```swift
enum AppCategory
```

## Discussion

Network slicing allows carriers to optimize their network for specific types of apps. The `AppCategory` enumeration defines the supported app types that can use network slicing.

A category is available for use only when you meet all of the following conditions:

- The carrier’s network supports the specific slice category (for example, a carrier may support communication slices, but not gaming slices).
- Your app has the appropriate entitlements for that category. To enable network slicing, you need to set the [5G Network Slicing Traffic Category](https://developer.apple.com/documentation/bundleresources/entitlements/com.apple.developer.networking.slicing.trafficcategory) entitlement.
- The device and network conditions allow network slicing.

Always check [`availableSliceAppCategories`](availablesliceappcategories.md) before attempting to activate a category because availability depends on both carrier network support and your app’s entitlements.

## Topics

### App categories

- [`CTSlicingManager.AppCategory.gaming`](appcategory/gaming.md) — An application category for gaming traffic requiring low latency.
- [`CTSlicingManager.AppCategory.communication`](appcategory/communication.md) — An application category for voice, video calling, and messaging services.
- [`CTSlicingManager.AppCategory.streaming`](appcategory/streaming.md) — An application category for audio and video streaming services.

### Category information

- [`description`](appcategory/description.md) — A string representation of the application category.

### Enumeration Cases

- [`CTSlicingManager.AppCategory.missionCritical`](appcategory/missioncritical.md) — An application category for mission-critical applications requiring guaranteed reliability.

### Type Properties

- [`allCases`](appcategory/allcases.md) — All application categories supported at the current OS version.

## Relationships

### Conforms To

- [`CaseIterable`](../../swift/caseiterable.md) — A type that provides a collection of all of its values.
- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
