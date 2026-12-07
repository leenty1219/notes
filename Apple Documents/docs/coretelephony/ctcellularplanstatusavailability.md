---
title: "CTCellularPlanStatusAvailability"
path: /documentation/coretelephony/ctcellularplanstatusavailability
url: https://developer.apple.com/documentation/coretelephony/ctcellularplanstatusavailability
kind: enum
module: Core Telephony
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# CTCellularPlanStatusAvailability

*Enumeration*

Constants that indicate whether the device has a cellular plan for the given phone number.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
enum CTCellularPlanStatusAvailability
```

## Overview

The [`getHintForPhoneNumber(_:completion:)`](ctcellularplanstatus/gethintforphonenumber(__completion_)~51381a.md) method returns this value alongside a [`CTCellularPlanStatusAvailabilityConfidence`](ctcellularplanstatusavailabilityconfidence.md) value in its completion handler.

## Topics

### Determining availability

- [`CTCellularPlanStatusAvailability.available`](ctcellularplanstatusavailability/available.md) — A status that indicates the phone number has an active cellular plan on the device.
- [`CTCellularPlanStatusAvailability.unavailable`](ctcellularplanstatusavailability/unavailable.md) — A status that indicates the phone number’s cellular plan is inactive or the system can’t determine the status.

### Creating an availability state

- [`init(rawValue:)`](ctcellularplanstatusavailability/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting a cellular plan status hint

- [`getHintForPhoneNumber(_:completion:)`](ctcellularplanstatus/gethintforphonenumber(__completion_)~51381a.md) — Provides an estimate of the system’s confidence of the existence of an active cellular plan for the device’s phone number.
- [`CTCellularPlanStatusAvailabilityConfidence`](ctcellularplanstatusavailabilityconfidence.md) — Constants that indicate the system’s confidence that the device has a cellular plan for a given phone number.
