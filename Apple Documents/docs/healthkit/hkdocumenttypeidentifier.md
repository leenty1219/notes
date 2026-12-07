---
title: "HKDocumentTypeIdentifier"
path: /documentation/healthkit/hkdocumenttypeidentifier
url: https://developer.apple.com/documentation/healthkit/hkdocumenttypeidentifier
kind: struct
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# HKDocumentTypeIdentifier

*Structure*

The identifiers for documents.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
struct HKDocumentTypeIdentifier
```

## Overview

To create an [`HKDocumentType`](hkdocumenttype.md) instance, pass an [`HKDocumentTypeIdentifier`](hkdocumenttypeidentifier.md) value to the [`documentType(forIdentifier:)`](hkobjecttype/documenttype(foridentifier_)~3ace96.md) method.

For the complete list of quantity type identifiers, see Document Types.

## Topics

### Document Types

- [`CDA`](hkdocumenttypeidentifier/cda.md) — The CDA Document type identifier, used when requesting permission to read or share CDA documents.

### Initializers

- [`init(rawValue:)`](hkdocumenttypeidentifier/init(rawvalue_)~856649.md) — Returns a newly initialized document type identifier using the provided string.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating document types

- [`documentType(forIdentifier:)`](hkobjecttype/documenttype(foridentifier_)~3ace96.md) — Returns the shared document type for the provided identifier.
