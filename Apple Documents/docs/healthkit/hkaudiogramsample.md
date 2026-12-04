---
title: "HKAudiogramSample"
path: /documentation/healthkit/hkaudiogramsample
url: https://developer.apple.com/documentation/healthkit/hkaudiogramsample
kind: class
module: HealthKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# HKAudiogramSample

*Class*

A sample that stores an audiogram.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class HKAudiogramSample
```

## Overview

This sample stores the results from a hearing test. The sample stores the audiogram data as an array of sensitivity points.

## Topics

### Creating Audiogram Samples

- [`init(sensitivityPoints:start:end:metadata:)`](hkaudiogramsample/init(sensitivitypoints_start_end_metadata_)~bc8c43.md) — Creates a new audiogram sample.

### Accessing Sensitivity Point Data

- [`sensitivityPoints`](hkaudiogramsample/sensitivitypoints.md) — An array of sensitivity point objects.

### Initializers

- [`init(sensitivityPoints:start:end:device:metadata:)`](hkaudiogramsample/init(sensitivitypoints_start_end_device_metadata_)~424eac.md)
- [`init(sensitivityPoints:startDate:endDate:device:metadata:)`](hkaudiogramsample/init(sensitivitypoints_startdate_enddate_device_metadata_)~7353f0.md)
- [`init(sensitivityPoints:startDate:endDate:metadata:)`](hkaudiogramsample/init(sensitivitypoints_startdate_enddate_metadata_)~3a7986.md)

## Relationships

### Inherits From

- [`HKSample`](hksample.md) — A HealthKit sample represents a piece of data associated with a start and end time.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Audiograms

- [`HKAudiogramSensitivityPoint`](hkaudiogramsensitivitypoint.md) — A hearing sensitivity reading associated with a hearing test.
