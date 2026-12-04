---
title: "HKCDADocument"
path: /documentation/healthkit/hkcdadocument
url: https://developer.apple.com/documentation/healthkit/hkcdadocument
kind: class
module: HealthKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+"
---

# HKCDADocument

*Class*

An object representing a Clinical Document Architecture (CDA) document in HealthKit.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+

```swift
class HKCDADocument
```

## Overview

CDA documents use XML to encode clinical documents so that they can be easily exchanged. For more information on the CDA document format, see the [Clinical Document Architecture, R2](http://www.hl7.org/implement/standards/product_brief.cfm?product_id=7) standard.

Do not instantiate `HKCDADocument` objects directly. Instead, create a new [`HKCDADocumentSample`](hkcdadocumentsample.md) object by calling the  [`init(data:start:end:metadata:)`](hkcdadocumentsample/init(data_start_end_metadata_)~ebe637.md) method, and passing the CDA’s XML data. HealthKit creates a `HKCDADocument` object for the XML, and assigns it to the sample’s [`document`](hkcdadocumentsample/document.md) property.

`HKCDADocument` objects are immutable. When you create a new document sample, HealthKit parses the title, patient name, author name, and custodian name from the XML to populates the document object’s properties. These properties cannot be changed.

As with many HealthKit classes, don’t subclass the [`HKCDADocument`](hkcdadocument.md) class.

## Topics

### Accessing the Document’s Data

- [`authorName`](hkcdadocument/authorname.md) — The document’s author.
- [`custodianName`](hkcdadocument/custodianname.md) — The name of the organization responsible for the document.
- [`documentData`](hkcdadocument/documentdata.md) — The CDA document stored as XML data.
- [`patientName`](hkcdadocument/patientname.md) — The patient’s name.
- [`title`](hkcdadocument/title.md) — The document’s title.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing the Document

- [`document`](hkcdadocumentsample/document.md) — The CDA document.
