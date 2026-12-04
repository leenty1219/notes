---
title: "nodePreserveDTD"
path: /documentation/foundation/xmlnode/options/nodepreservedtd
url: https://developer.apple.com/documentation/foundation/xmlnode/options/nodepreservedtd
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# nodePreserveDTD

*Type Property*

Specifies that declarations in a DTD should be preserved until it the DTD is modified. For example, parameter entities are by default expanded; with this option, they are written out as they originally occur in the DTD.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
static var nodePreserveDTD: XMLNode.Options { get }
```

## See Also

### Constants

- [`documentIncludeContentTypeDeclaration`](documentincludecontenttypedeclaration.md) — Includes a content type declaration for HTML or XHTML in the output of the document.
- [`documentTidyHTML`](documenttidyhtml.md) — Formats HTML into valid XHTML during processing of the document.
- [`documentTidyXML`](documenttidyxml.md) — Changes malformed XML into valid XML during processing of the document.
- [`documentValidate`](documentvalidate.md) — Validates this document against its DTD (internal or external) or XML Schema.
- [`documentXInclude`](documentxinclude.md) — Replaces all XInclude nodes in the document with the nodes referred to.
- [`nodeCompactEmptyElement`](nodecompactemptyelement.md) — Requests that an element should be contracted when empty; for example, `<flag/>`.
- [`nodeExpandEmptyElement`](nodeexpandemptyelement.md) — Requests that an element should be expanded when empty; for example, `<flag></flag>`. This is the default.
- [`nodeIsCDATA`](nodeiscdata.md) — Specifies that a text node contains and is written out as a CDATA section.
- [`nodeLoadExternalEntitiesAlways`](nodeloadexternalentitiesalways.md) — Requests that external entities are always loaded.
- [`nodeLoadExternalEntitiesNever`](nodeloadexternalentitiesnever.md) — Requests that external entities are never loaded.
- [`nodeLoadExternalEntitiesSameOriginOnly`](nodeloadexternalentitiessameoriginonly.md) — Requests that external entities are always loaded and only applies when a URL has been provided.
- [`nodeNeverEscapeContents`](nodeneverescapecontents.md)
- [`nodePreserveAll`](nodepreserveall.md)
- [`nodePreserveAttributeOrder`](nodepreserveattributeorder.md) — Requests that NSXMLNode preserve the order of attributes as in the source XML.
- [`nodePreserveCDATA`](nodepreservecdata.md) — Requests that NSXMLNode preserve CDATA blocks where defined in the input XML.
