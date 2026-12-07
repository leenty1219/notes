---
title: "HKInsulinDeliveryReason"
path: /documentation/healthkit/hkinsulindeliveryreason
url: https://developer.apple.com/documentation/healthkit/hkinsulindeliveryreason
kind: enum
module: HealthKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+"
---

# HKInsulinDeliveryReason

*Enumeration*

Possible reasons for administering insulin.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+

```swift
enum HKInsulinDeliveryReason
```

## Topics

### Delivery Reasons

- [`HKInsulinDeliveryReason.basal`](hkinsulindeliveryreason/basal.md) — Insulin administered to meet the user’s basic metabolic needs.
- [`HKInsulinDeliveryReason.bolus`](hkinsulindeliveryreason/bolus.md) — Insulin administered to meet the user’s episodic requirements.

### Initializers

- [`init(rawValue:)`](hkinsulindeliveryreason/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
