---
title: "HKQueryDescriptor"
path: /documentation/healthkit/hkquerydescriptor
url: https://developer.apple.com/documentation/healthkit/hkquerydescriptor
kind: class
module: HealthKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 13.0+, visionOS 1.0+, watchOS 8.0+"
---

# HKQueryDescriptor

*Class*

A descriptor that specifies a set of samples based on the data type and a predicate.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 13.0+, visionOS 1.0+, watchOS 8.0+

```swift
class HKQueryDescriptor
```

## Overview

Use descriptors to create queries that return multiple data types. You can use descriptors when creating [`HKSampleQuery`](hksamplequery.md), [`HKAnchoredObjectQuery`](hkanchoredobjectquery.md), or [`HKObserverQuery`](hkobserverquery.md) instances.

## Topics

### Creating Query Descriptors

- [`init(sampleType:predicate:)`](hkquerydescriptor/init(sampletype_predicate_)~441026.md) — Creates a new descriptor for the data type and predicate you provided.

### Accessing Descriptor Data

- [`predicate`](hkquerydescriptor/predicate.md) — The predicate that filters samples matching this descriptor.
- [`sampleType`](hkquerydescriptor/sampletype.md) — The data type of samples that match this descriptor.

### Initializers

- [`init(coder:)`](hkquerydescriptor/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Basic queries

- [`HKSampleQueryDescriptor`](hksamplequerydescriptor.md) — A query interface that reads samples using Swift concurrency.
- [`HKSampleQuery`](hksamplequery.md) — A general query that returns a snapshot of all the matching samples currently saved in the HealthKit store.
- [`HKCorrelationQuery`](hkcorrelationquery.md) — A query that performs complex searches based on the correlation’s contents, and returns a snapshot of all matching samples.
- [`HKQuery`](hkquery.md) — An abstract class for all the query classes in HealthKit.
