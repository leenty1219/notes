---
title: "ProcessInfo.ThermalState"
path: /documentation/foundation/processinfo/thermalstate-swift.enum
url: https://developer.apple.com/documentation/foundation/processinfo/thermalstate-swift.enum
kind: enum
module: Foundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.10.3+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# ProcessInfo.ThermalState

*Enumeration*

Values used to indicate the system’s thermal state.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.10.3+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
enum ThermalState
```

## Overview

These values are used by the [`ProcessInfo`](../processinfo.md) class as return values for [`thermalState`](thermalstate-swift.property.md).

For information about testing your app under different thermal states, see [Test under adverse device conditions](https://help.apple.com/xcode/mac/current/#/dev308429d42).

## Topics

### Constants

- [`ProcessInfo.ThermalState.nominal`](thermalstate-swift.enum/nominal.md) — The thermal state is within normal limits.
- [`ProcessInfo.ThermalState.fair`](thermalstate-swift.enum/fair.md) — The thermal state is slightly elevated.
- [`ProcessInfo.ThermalState.serious`](thermalstate-swift.enum/serious.md) — The thermal state is high.
- [`ProcessInfo.ThermalState.critical`](thermalstate-swift.enum/critical.md) — The thermal state is significantly impacting the performance of the system and the device needs to cool down.

### Initializers

- [`init(rawValue:)`](thermalstate-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting the thermal state

- [`thermalState`](thermalstate-swift.property.md) — The current thermal state of the system.
