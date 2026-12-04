---
title: "CFXMLEntityTypeCode"
path: /documentation/corefoundation/cfxmlentitytypecode
url: https://developer.apple.com/documentation/corefoundation/cfxmlentitytypecode
kind: enum
module: Core Foundation
platforms: "macOS"
---

# CFXMLEntityTypeCode

*Enumeration*

The entity type identification codes that the parser uses to describe XML entities.

**Availability:** macOS

```swift
enum CFXMLEntityTypeCode
```

## Overview

These codes are used with the [`CFXMLEntityInfo`](cfxmlentityinfo.md) and [`CFXMLEntityReferenceInfo`](cfxmlentityreferenceinfo.md) structures.

## Topics

### Constants

- [`CFXMLEntityTypeCode.parameter`](cfxmlentitytypecode/parameter.md) — Implies a parsed, internal entity.
- [`CFXMLEntityTypeCode.parsedInternal`](cfxmlentitytypecode/parsedinternal.md) — Indicates a parsed, internal entity.
- [`CFXMLEntityTypeCode.parsedExternal`](cfxmlentitytypecode/parsedexternal.md) — Indicates a parsed, external entity.
- [`CFXMLEntityTypeCode.unparsed`](cfxmlentitytypecode/unparsed.md) — Indicates an unparsed entity.
- [`CFXMLEntityTypeCode.character`](cfxmlentitytypecode/character.md) — Indicates a character entity type.

### Initializers

- [`init(rawValue:)`](cfxmlentitytypecode/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Constants

- [Node Current Version](1443311-node-current-version.md) — The version of a CFXMLNode object.
- [`CFXMLNodeTypeCode`](cfxmlnodetypecode.md) — The various XML data type identification codes that the parser uses to describe XML structures.
