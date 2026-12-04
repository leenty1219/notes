---
title: "HKMetadataKeyInsulinDeliveryReason"
path: /documentation/healthkit/hkmetadatakeyinsulindeliveryreason
url: https://developer.apple.com/documentation/healthkit/hkmetadatakeyinsulindeliveryreason
kind: var
module: HealthKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+"
---

# HKMetadataKeyInsulinDeliveryReason

*Global Variable*

The medical reason for administering insulin.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+

```swift
let HKMetadataKeyInsulinDeliveryReason: String
```

## Discussion

This key is required for [`insulinDelivery`](hkquantitytypeidentifier/insulindelivery.md) samples. It takes an [`NSNumber`](../foundation/nsnumber.md) object containing a [`HKInsulinDeliveryReason`](hkinsulindeliveryreason.md) value.

## Topics

### Valid Delivery Reasons

- [`HKInsulinDeliveryReason`](hkinsulindeliveryreason.md) — Possible reasons for administering insulin.
