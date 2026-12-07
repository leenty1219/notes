---
title: "init(healthStore:device:)"
path: /documentation/healthkit/hkworkoutroutebuilder/init(healthstore:device:)
url: https://developer.apple.com/documentation/healthkit/hkworkoutroutebuilder/init(healthstore:device:)
kind: init
module: HealthKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+"
---

# init(healthStore:device:)

*Initializer*

Creates and returns a new workout route builder.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+

```swift
init(healthStore: HKHealthStore, device: HKDevice?)
```

## Parameters

- `healthStore`: The HealthKit store.
- `device`: An object representing the device that provided the location data. Pass `nil` if the app is generating its own location data (for example, using [`Core Location`](../../corelocation.md)).

## Return Value

A newly initialized workout route builder.

### Discussion

Use of this initializer is discouraged. Use [`seriesBuilder(for:)`](../hkworkoutbuilder/seriesbuilder(for_)~e1ef5a.md) instead.

## See Also

### Creating the builder

- [`seriesBuilder(for:)`](../hkworkoutbuilder/seriesbuilder(for_)~e1ef5a.md) — Returns the series builder for the specified type, creating a new builder, if necessary.
