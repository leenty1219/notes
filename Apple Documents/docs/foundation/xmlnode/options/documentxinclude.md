---
title: "documentXInclude"
path: /documentation/foundation/xmlnode/options/documentxinclude
url: https://developer.apple.com/documentation/foundation/xmlnode/options/documentxinclude
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# documentXInclude

*Type Property*

Replaces all XInclude nodes in the document with the nodes referred to.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
static var documentXInclude: XMLNode.Options { get }
```

## Discussion

XInclude allows clients to include parts of another XML document within a document.

(Input)

## See Also

### Constants

- [`documentTidyHTML`](documenttidyhtml.md) — Formats HTML into valid XHTML during processing of the document.
- [`documentTidyXML`](documenttidyxml.md) — Changes malformed XML into valid XML during processing of the document.
- [`documentValidate`](documentvalidate.md) — Validates this document against its DTD (internal or external) or XML Schema.
- [`documentIncludeContentTypeDeclaration`](documentincludecontenttypedeclaration.md) — Includes a content type declaration for HTML or XHTML in the output of the document.
