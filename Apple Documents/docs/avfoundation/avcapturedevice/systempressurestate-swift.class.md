---
title: "AVCaptureDevice.SystemPressureState"
path: /documentation/avfoundation/avcapturedevice/systempressurestate-swift.class
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/systempressurestate-swift.class
kind: class
module: AVFoundation
platforms: "iOS 11.1+, iPadOS 11.1+, Mac Catalyst 14.0+, tvOS 17.0+, visionOS 1.0+"
---

# AVCaptureDevice.SystemPressureState

*Class*

An object that provides information about OS and hardware status affecting capture system performance and availability.

**Availability:** iOS 11.1+, iPadOS 11.1+, Mac Catalyst 14.0+, tvOS 17.0+, visionOS 1.0+

```swift
class SystemPressureState
```

## Overview

The performance and availability of the camera capture system on an iOS device is subject to several external factors, such as power usage and device temperature. If during a capture session the total system pressure reaches excessive levels, the capture system automatically shuts down, causing a session interruption (see [`wasInterruptedNotification`](../avcapturesession/wasinterruptednotification.md)). Under less heavy pressure, the system may automatically reduce capture quality.

Key-value observe the capture device’s [`systemPressureState`](systempressurestate-swift.property.md) property to monitor its state, and take action to reduce the performance impact of your capture session when system pressure increases—for example, by reducing the capture frame rate.

## Topics

### Overall level

- [`level`](systempressurestate-swift.class/level-swift.property.md) — The overall level of performance constraints on the capture system.
- [`AVCaptureDevice.SystemPressureState.Level`](systempressurestate-swift.class/level-swift.struct.md) — A structure that defines system pressure state levels.

### Contributing factors

- [`factors`](systempressurestate-swift.class/factors-swift.property.md) — The set of underlying causes for the system pressure level.
- [`AVCaptureDevice.SystemPressureState.Factors`](systempressurestate-swift.class/factors-swift.struct.md) — A structure that defines the factors affecting capture system performance.

## Relationships

### Inherits From

- [`NSObject`](../../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Monitoring system pressure

- [`systemPressureState`](systempressurestate-swift.property.md) — A value that indicates the capture device’s current system pressure state.
- [`AVCaptureSessionInterruptionSystemPressureStateKey`](../avcapturesessioninterruptionsystempressurestatekey.md) — A key to retrieve a state value that indicates the system pressure level and contributing factors that caused the interruption.
