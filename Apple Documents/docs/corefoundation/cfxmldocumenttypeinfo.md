---
title: "CFXMLDocumentTypeInfo"
path: /documentation/corefoundation/cfxmldocumenttypeinfo
url: https://developer.apple.com/documentation/corefoundation/cfxmldocumenttypeinfo
kind: struct
module: Core Foundation
platforms: "macOS"
---

# CFXMLDocumentTypeInfo

*Structure*

Contains the external ID of the DTD.

**Availability:** macOS

```swift
struct CFXMLDocumentTypeInfo
```

## Overview

A pointer to this structure is included in the CFXMLNode object passed to your application when the parser encounters the beginning of the DTD. Use the [`CFXMLNodeGetInfoPtr`](cfxmlnodegetinfoptr.md) function to obtain a pointer to this structure.

## Topics

### Initializers

- [`init()`](cfxmldocumenttypeinfo/init().md)
- [`init(externalID:)`](cfxmldocumenttypeinfo/init(externalid_)~30992e.md)

### Instance Properties

- [`externalID`](cfxmldocumenttypeinfo/externalid.md) — The external ID of the DTD.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)

## See Also

### Data Types

- [`CFXMLAttributeDeclarationInfo`](cfxmlattributedeclarationinfo.md) — Contains information about an element attribute definition.
- [`CFXMLAttributeListDeclarationInfo`](cfxmlattributelistdeclarationinfo.md) — Contains a list of the attributes associated with an element.
- [`CFXMLDocumentInfo`](cfxmldocumentinfo.md) — Contains the source URL and text encoding information for the XML document.
- [`CFXMLElementInfo`](cfxmlelementinfo.md) — Contains a list of element attributes packaged as CFDictionary key/value pairs.
- [`CFXMLElementTypeDeclarationInfo`](cfxmlelementtypedeclarationinfo.md) — Contains a description of the element type.
- [`CFXMLEntityInfo`](cfxmlentityinfo.md) — Contains information describing an XML entity.
- [`CFXMLEntityReferenceInfo`](cfxmlentityreferenceinfo.md) — Contains information describing an XML entity reference.
- [`CFXMLExternalID`](cfxmlexternalid.md) — Contains the system and public IDs for an external entity reference.
- [`CFXMLNotationInfo`](cfxmlnotationinfo.md) — Contains the external ID of the notation.
- [`CFXMLProcessingInstructionInfo`](cfxmlprocessinginstructioninfo.md) — Contains the text of the processing instruction.
