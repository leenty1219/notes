---
title: "init(_:)"
path: /documentation/healthkit/hkelectrocardiogramquerydescriptor/init(_:)
url: https://developer.apple.com/documentation/healthkit/hkelectrocardiogramquerydescriptor/init(_:)
kind: init
module: HealthKit
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+"
---

# init(_:)

*Initializer*

Creates a query descriptor that reads voltage measurements from the provided electrocardiogram sample.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+

```swift
init(_ electrocardiogram: HKElectrocardiogram)
```

## Parameters

- `electrocardiogram`: An electrocardiogram sample that contains voltage measurements.
