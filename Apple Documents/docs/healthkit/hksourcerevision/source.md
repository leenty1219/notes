---
title: "source"
path: /documentation/healthkit/hksourcerevision/source
url: https://developer.apple.com/documentation/healthkit/hksourcerevision/source
kind: property
module: HealthKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# source

*Instance Property*

The source for a sample.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
var source: HKSource { get }
```

## Discussion

This property contains an [`HKSource`](../hksource.md) object representing the app that saved the data into the HealthKit store. The source can also represent a hardware device that writes data directly to HealthKit (for example, an iPhone, Apple Watch, or Bluetooth LE heart rate monitor). Before iOS 9.0, the companion app for other peripherals also saved device information in the object’s [`source`](source.md) property.

## See Also

### Accessing Source and Version Information

- [`version`](version.md) — A string that identifies a particular version of the source.
- [`operatingSystemVersion`](operatingsystemversion.md) — A string that identifies the operating system used to save a sample.
- [`productType`](producttype.md) — A string that identifies the device used to save a sample.
