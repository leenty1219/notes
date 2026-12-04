---
title: "CFXMLElementTypeDeclarationInfo"
path: /documentation/corefoundation/cfxmlelementtypedeclarationinfo
url: https://developer.apple.com/documentation/corefoundation/cfxmlelementtypedeclarationinfo
kind: struct
module: Core Foundation
platforms: "macOS"
---

# CFXMLElementTypeDeclarationInfo

*Structure*

Contains a description of the element type.

**Availability:** macOS

```swift
struct CFXMLElementTypeDeclarationInfo
```

## Overview

A pointer to this structure is included in the CFXMLNode passed to your application when the parser encounters and element type declaration. Use the [`CFXMLNodeGetInfoPtr`](cfxmlnodegetinfoptr.md) function to obtain a pointer to this structure.

## Topics

### Initializers

- [`init()`](cfxmlelementtypedeclarationinfo/init().md)
- [`init(contentDescription:)`](cfxmlelementtypedeclarationinfo/init(contentdescription_)~b8c9bf.md)

### Instance Properties

- [`contentDescription`](cfxmlelementtypedeclarationinfo/contentdescription.md) — A textual description of the element type.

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
- [`CFXMLEntityInfo`](cfxmlentityinfo.md) — Contains information describing an XML entity.
- [`CFXMLEntityReferenceInfo`](cfxmlentityreferenceinfo.md) — Contains information describing an XML entity reference.
- [`CFXMLExternalID`](cfxmlexternalid.md) — Contains the system and public IDs for an external entity reference.
- [`CFXMLNotationInfo`](cfxmlnotationinfo.md) — Contains the external ID of the notation.
- [`CFXMLProcessingInstructionInfo`](cfxmlprocessinginstructioninfo.md) — Contains the text of the processing instruction.
