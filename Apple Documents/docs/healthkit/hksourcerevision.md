---
title: "HKSourceRevision"
path: /documentation/healthkit/hksourcerevision
url: https://developer.apple.com/documentation/healthkit/hksourcerevision
kind: class
module: HealthKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKSourceRevision

*Class*

An object indicating the source of a HealthKit sample.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
class HKSourceRevision
```

## Mentioned in

- [About the HealthKit framework](about-the-healthkit-framework.md)

## Overview

The [`HKSourceRevision`](hksourcerevision.md) class acts as a wrapper for the [`HKSource`](hksource.md) class, adding information about the source’s version, operating system, and product type.

Source revision objects are immutable: you set the source revision’s properties when you create the object, and they cannot change.

When an [`HKObject`](hkobject.md) instance is created, its [`sourceRevision`](hkobject/sourcerevision.md) property is set to `nil`. When the object is saved to the HealthKit store, HealthKit assigns a new source revision to the object’s [`sourceRevision`](hkobject/sourcerevision.md) property. The source revision can be accessed only on objects retrieved from the HealthKit store.

### Subclassing Source Revisions

As with many HealthKit classes, don’t subclass the [`HKSourceRevision`](hksourcerevision.md) class.

## Topics

### Creating Source Revision Objects

- [`init(source:version:)`](hksourcerevision/init(source_version_)~83a1f1.md) — Initializes a new source revision object with the provided source and version information.
- [`init(source:version:productType:operatingSystemVersion:)`](hksourcerevision/init(source_version_producttype_operatingsystemversion_)~379b42.md) — Initializes a new source revision object with the provided source, version, product type, and operating system.

### Accessing Source and Version Information

- [`source`](hksourcerevision/source.md) — The source for a sample.
- [`version`](hksourcerevision/version.md) — A string that identifies a particular version of the source.
- [`operatingSystemVersion`](hksourcerevision/operatingsystemversion.md) — A string that identifies the operating system used to save a sample.
- [`productType`](hksourcerevision/producttype.md) — A string that identifies the device used to save a sample.

### Initializers

- [`init(coder:)`](hksourcerevision/init(coder_)~4dd5ba.md)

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

### Sources and devices

- [`HKSourceQueryDescriptor`](hksourcequerydescriptor.md) — A query interface that uses Swift concurrency to read the apps and devices that produced the matching samples.
- [`HKSource`](hksource.md) — An object indicating the app or device that created a HealthKit sample
- [`HKDevice`](hkdevice.md) — A device that generates data for HealthKit.
- [`HKSourceQuery`](hksourcequery.md) — A query that returns a list of sources, such as apps and devices, that have saved matching queries to the HealthKit store.
