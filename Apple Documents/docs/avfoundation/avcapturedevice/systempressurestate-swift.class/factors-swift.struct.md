---
title: "AVCaptureDevice.SystemPressureState.Factors"
path: /documentation/avfoundation/avcapturedevice/systempressurestate-swift.class/factors-swift.struct
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/systempressurestate-swift.class/factors-swift.struct
kind: struct
module: AVFoundation
platforms: "iOS 11.1+, iPadOS 11.1+, Mac Catalyst 14.0+, tvOS 17.0+, visionOS 1.0+"
---

# AVCaptureDevice.SystemPressureState.Factors

*Structure*

A structure that defines the factors affecting capture system performance.

**Availability:** iOS 11.1+, iPadOS 11.1+, Mac Catalyst 14.0+, tvOS 17.0+, visionOS 1.0+

```swift
struct Factors
```

## Topics

### System pressure factors

- [`systemTemperature`](factors-swift.struct/systemtemperature.md) — The entire system is under elevated thermal load.
- [`peakPower`](factors-swift.struct/peakpower.md) — The system’s peak power requirements exceed the battery’s current capacity.
- [`depthModuleTemperature`](factors-swift.struct/depthmoduletemperature.md) — The module capturing depth information is operating at an elevated temperature.
- [`cameraTemperature`](factors-swift.struct/cameratemperature.md) — The camera module is operating at an elevated temperature.

### Initializers

- [`init(rawValue:)`](factors-swift.struct/init(rawvalue_)~856649.md) — Creates a system pressure factor from its raw string value.

### Type Properties

- [`batteryStress`](factors-swift.struct/batterystress.md) — Indicates that under the current battery conditions, the device will shut down within 30 seconds if system load is not reduced.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../../swift/bitwisecopyable.md)
- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Contributing factors

- [`factors`](factors-swift.property.md) — The set of underlying causes for the system pressure level.
