---
title: "CFXMLEntityReferenceInfo"
path: /documentation/corefoundation/cfxmlentityreferenceinfo
url: https://developer.apple.com/documentation/corefoundation/cfxmlentityreferenceinfo
kind: struct
module: Core Foundation
platforms: "macOS"
---

# CFXMLEntityReferenceInfo

*Structure*

Contains information describing an XML entity reference.

**Availability:** macOS

```swift
struct CFXMLEntityReferenceInfo
```

## Overview

A pointer to this structure is included in the CFXMLNode object passed to your application when the parser encounters an entity reference. Use the [`CFXMLNodeGetInfoPtr`](cfxmlnodegetinfoptr.md) function to obtain the pointer.

## Topics

### Initializers

- [`init()`](cfxmlentityreferenceinfo/init().md)
- [`init(entityType:)`](cfxmlentityreferenceinfo/init(entitytype_)~cf09cf.md)

### Instance Properties

- [`entityType`](cfxmlentityreferenceinfo/entitytype.md) — The entity type code.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Data Types

- [`CFXMLAttributeDeclarationInfo`](cfxmlattributedeclarationinfo.md) — Contains information about an element attribute definition.
- [`CFXMLAttributeListDeclarationInfo`](cfxmlattributelistdeclarationinfo.md) — Contains a list of the attributes associated with an element.
- [`CFXMLDocumentInfo`](cfxmldocumentinfo.md) — Contains the source URL and text encoding information for the XML document.
- [`CFXMLDocumentTypeInfo`](cfxmldocumenttypeinfo.md) — Contains the external ID of the DTD.
- [`CFXMLElementInfo`](cfxmlelementinfo.md) — Contains a list of element attributes packaged as CFDictionary key/value pairs.
- [`CFXMLElementTypeDeclarationInfo`](cfxmlelementtypedeclarationinfo.md) — Contains a description of the element type.
- [`CFXMLEntityInfo`](cfxmlentityinfo.md) — Contains information describing an XML entity.
- [`CFXMLExternalID`](cfxmlexternalid.md) — Contains the system and public IDs for an external entity reference.
- [`CFXMLNotationInfo`](cfxmlnotationinfo.md) — Contains the external ID of the notation.
- [`CFXMLProcessingInstructionInfo`](cfxmlprocessinginstructioninfo.md) — Contains the text of the processing instruction.
