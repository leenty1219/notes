---
title: "init(sample:quantityHandler:)"
path: /documentation/healthkit/hkquantityseriessamplequery/init(sample:quantityhandler:)
url: https://developer.apple.com/documentation/healthkit/hkquantityseriessamplequery/init(sample:quantityhandler:)
kind: init
module: HealthKit
platforms: "iOS 12.0+ (deprecated 13.0), iPadOS 12.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS, visionOS 1.0+ (deprecated 1.0), watchOS 5.0+ (deprecated 6.0)"
---

# init(sample:quantityHandler:)

*Initializer*

Creates a new series query.

**Availability:** iOS 12.0+ (deprecated 13.0), iPadOS 12.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS, visionOS 1.0+ (deprecated 1.0), watchOS 5.0+ (deprecated 6.0)

```swift
init(sample quantitySample: HKQuantitySample, quantityHandler: @escaping @Sendable (HKQuantitySeriesSampleQuery, HKQuantity?, Date?, Bool, (any Error)?) -> Void)
```
