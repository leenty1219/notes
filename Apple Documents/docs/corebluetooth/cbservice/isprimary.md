---
title: "isPrimary"
path: /documentation/corebluetooth/cbservice/isprimary
url: https://developer.apple.com/documentation/corebluetooth/cbservice/isprimary
kind: property
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isPrimary

*Instance Property*

A Boolean value that indicates whether the type of service is primary or secondary.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var isPrimary: Bool { get }
```

## Discussion

A peripheral’s service is either primary or secondary. A primary service describes the primary function of a device. A secondary service describes a service that’s relevant only in the context of another service that references it. For example, the primary service of a heart rate monitor may be to expose heart rate data from the monitor’s heart rate sensor. In this example, a secondary service may be to expose the sensor’s battery data.

If the value of this property is [`true`](../../swift/true.md), the type of service is primary. If the value of this property is [`false`](../../swift/false.md), the type of service is secondary.

## See Also

### Identifying a Service

- [`peripheral`](peripheral.md) — The peripheral to which this service belongs.
