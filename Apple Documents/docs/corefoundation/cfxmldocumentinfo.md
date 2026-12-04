---
title: "CFXMLDocumentInfo"
path: /documentation/corefoundation/cfxmldocumentinfo
url: https://developer.apple.com/documentation/corefoundation/cfxmldocumentinfo
kind: struct
module: Core Foundation
platforms: "macOS"
---

# CFXMLDocumentInfo

*Structure*

Contains the source URL and text encoding information for the XML document.

**Availability:** macOS

```swift
struct CFXMLDocumentInfo
```

## Overview

A pointer to this structure is included in the CFXMLNode object passed to your application when the parser encounters the XML declaration. Use the [`CFXMLNodeGetInfoPtr`](cfxmlnodegetinfoptr.md) function to obtain the pointer.

## Topics

### Initializers

- [`init()`](cfxmldocumentinfo/init().md)
- [`init(sourceURL:encoding:)`](cfxmldocumentinfo/init(sourceurl_encoding_)~a195e5.md)

### Instance Properties

- [`encoding`](cfxmldocumentinfo/encoding.md) — The text encoding of the XML document.
- [`sourceURL`](cfxmldocumentinfo/sourceurl.md) — The source URL of the XML document.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)

## See Also

### Data Types

- [`CFXMLAttributeDeclarationInfo`](cfxmlattributedeclarationinfo.md) — Contains information about an element attribute definition.
- [`CFXMLAttributeListDeclarationInfo`](cfxmlattributelistdeclarationinfo.md) — Contains a list of the attributes associated with an element.
- [`CFXMLDocumentTypeInfo`](cfxmldocumenttypeinfo.md) — Contains the external ID of the DTD.
- [`CFXMLElementInfo`](cfxmlelementinfo.md) — Contains a list of element attributes packaged as CFDictionary key/value pairs.
- [`CFXMLElementTypeDeclarationInfo`](cfxmlelementtypedeclarationinfo.md) — Contains a description of the element type.
- [`CFXMLEntityInfo`](cfxmlentityinfo.md) — Contains information describing an XML entity.
- [`CFXMLEntityReferenceInfo`](cfxmlentityreferenceinfo.md) — Contains information describing an XML entity reference.
- [`CFXMLExternalID`](cfxmlexternalid.md) — Contains the system and public IDs for an external entity reference.
- [`CFXMLNotationInfo`](cfxmlnotationinfo.md) — Contains the external ID of the notation.
- [`CFXMLProcessingInstructionInfo`](cfxmlprocessinginstructioninfo.md) — Contains the text of the processing instruction.
