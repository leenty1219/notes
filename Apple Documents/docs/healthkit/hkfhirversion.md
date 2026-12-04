---
title: "HKFHIRVersion"
path: /documentation/healthkit/hkfhirversion
url: https://developer.apple.com/documentation/healthkit/hkfhirversion
kind: class
module: HealthKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+"
---

# HKFHIRVersion

*Class*

The FHIR version.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+

```swift
class HKFHIRVersion
```

## Overview

Use an [`HKFHIRVersion`](hkfhirversion.md) instance to represent the version of the Fast Healthcare Interoperability Resources (FHIR) standard used to create a [`HKFHIRResource`](hkfhirresource.md) sample.

## Topics

### Creating Version Objects

- [`init(fromVersionString:)`](hkfhirversion/init(fromversionstring_)~828026.md) — Creates an FHIR version object from a string representation of the version.
- [`primaryDSTU2()`](hkfhirversion/primarydstu2().md) — Returns the primary Second Draft Standard for Trial Use (DSTU2) version.
- [`primaryR4()`](hkfhirversion/primaryr4().md) — Returns the primary Release 4 (R4) version.

### Accessing Version Data

- [`majorVersion`](hkfhirversion/majorversion.md) — The standard’s major version number.
- [`minorVersion`](hkfhirversion/minorversion.md) — The standard’s minor version number.
- [`patchVersion`](hkfhirversion/patchversion.md) — The standard’s patch version number.
- [`stringRepresentation`](hkfhirversion/stringrepresentation.md) — A string representation of the version.

### Accessing the Release

- [`fhirRelease`](hkfhirversion/fhirrelease.md) — An official release of the FHIR specification.
- [`HKFHIRRelease`](hkfhirrelease.md) — Official releases of the FHIR specification.

### Initializers

- [`init(coder:)`](hkfhirversion/init(coder_)~4dd5ba.md)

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

### Accessing FHIR Data

- [`identifier`](hkfhirresource/identifier.md) — The value from the FHIR resource’s `id` field.
- [`fhirVersion`](hkfhirresource/fhirversion.md) — The FHIR version used by this resource.
- [`resourceType`](hkfhirresource/resourcetype.md) — The value from the FHIR resource’s `resourceType` field.
- [`HKFHIRResourceType`](hkfhirresourcetype.md) — The FHIR resource types supported in HealthKit.
- [`sourceURL`](hkfhirresource/sourceurl.md) — The full URL for the source of the FHIR resource.
- [`data`](hkfhirresource/data.md) — The JSON representation of the FHIR resource.
