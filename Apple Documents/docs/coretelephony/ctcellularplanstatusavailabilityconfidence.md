---
title: "CTCellularPlanStatusAvailabilityConfidence"
path: /documentation/coretelephony/ctcellularplanstatusavailabilityconfidence
url: https://developer.apple.com/documentation/coretelephony/ctcellularplanstatusavailabilityconfidence
kind: enum
module: Core Telephony
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# CTCellularPlanStatusAvailabilityConfidence

*Enumeration*

Constants that indicate the system’s confidence that the device has a cellular plan for a given phone number.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
enum CTCellularPlanStatusAvailabilityConfidence
```

## Overview

The [`getHintForPhoneNumber(_:completion:)`](ctcellularplanstatus/gethintforphonenumber(__completion_)~51381a.md) method returns a value of this type in its completion handler along with the [`CTCellularPlanStatusAvailability`](ctcellularplanstatusavailability.md) determination to which it applies. Evaluate the values together when your app considers the result.

## Topics

### Determining a confidence level

- [`CTCellularPlanStatusAvailabilityConfidence.high`](ctcellularplanstatusavailabilityconfidence/high.md) — A high level of confidence about the availability of a cellular plan.
- [`CTCellularPlanStatusAvailabilityConfidence.low`](ctcellularplanstatusavailabilityconfidence/low.md) — A low level of confidence about the availability of a cellular plan.

### Creating a confidence level

- [`init(rawValue:)`](ctcellularplanstatusavailabilityconfidence/init(rawvalue_)~856649.md)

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
- [`CTCellularPlanStatusAvailability`](ctcellularplanstatusavailability.md) — Constants that indicate whether the device has a cellular plan for the given phone number.
