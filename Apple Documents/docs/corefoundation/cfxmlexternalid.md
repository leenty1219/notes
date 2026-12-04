---
title: "CFXMLExternalID"
path: /documentation/corefoundation/cfxmlexternalid
url: https://developer.apple.com/documentation/corefoundation/cfxmlexternalid
kind: struct
module: Core Foundation
platforms: "macOS"
---

# CFXMLExternalID

*Structure*

Contains the system and public IDs for an external entity reference.

**Availability:** macOS

```swift
struct CFXMLExternalID
```

## Overview

This structure is part of the definition of the [`CFXMLDocumentTypeInfo`](cfxmldocumenttypeinfo.md), [`CFXMLNotationInfo`](cfxmlnotationinfo.md), and [`CFXMLEntityInfo`](cfxmlentityinfo.md) structures.

## Topics

### Initializers

- [`init()`](cfxmlexternalid/init().md)
- [`init(systemID:publicID:)`](cfxmlexternalid/init(systemid_publicid_)~adbe96.md)

### Instance Properties

- [`publicID`](cfxmlexternalid/publicid.md) — The publicID string.
- [`systemID`](cfxmlexternalid/systemid.md) — The systemID URL.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)

## See Also

### Data Types

- [`CFXMLAttributeDeclarationInfo`](cfxmlattributedeclarationinfo.md) — Contains information about an element attribute definition.
- [`CFXMLAttributeListDeclarationInfo`](cfxmlattributelistdeclarationinfo.md) — Contains a list of the attributes associated with an element.
- [`CFXMLDocumentInfo`](cfxmldocumentinfo.md) — Contains the source URL and text encoding information for the XML document.
- [`CFXMLDocumentTypeInfo`](cfxmldocumenttypeinfo.md) — Contains the external ID of the DTD.
- [`CFXMLElementInfo`](cfxmlelementinfo.md) — Contains a list of element attributes packaged as CFDictionary key/value pairs.
- [`CFXMLElementTypeDeclarationInfo`](cfxmlelementtypedeclarationinfo.md) — Contains a description of the element type.
- [`CFXMLEntityInfo`](cfxmlentityinfo.md) — Contains information describing an XML entity.
- [`CFXMLEntityReferenceInfo`](cfxmlentityreferenceinfo.md) — Contains information describing an XML entity reference.
- [`CFXMLNotationInfo`](cfxmlnotationinfo.md) — Contains the external ID of the notation.
- [`CFXMLProcessingInstructionInfo`](cfxmlprocessinginstructioninfo.md) — Contains the text of the processing instruction.
