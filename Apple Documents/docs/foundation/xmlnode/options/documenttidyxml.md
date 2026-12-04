---
title: "documentTidyXML"
path: /documentation/foundation/xmlnode/options/documenttidyxml
url: https://developer.apple.com/documentation/foundation/xmlnode/options/documenttidyxml
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# documentTidyXML

*Type Property*

Changes malformed XML into valid XML during processing of the document.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
static var documentTidyXML: XMLNode.Options { get }
```

## Discussion

It also eliminates “pretty-printing” formatting, such as leading tab characters. It does respect the `xml:space="preserve"` attribute.

(Input)

## See Also

### Constants

- [`documentTidyHTML`](documenttidyhtml.md) — Formats HTML into valid XHTML during processing of the document.
- [`documentValidate`](documentvalidate.md) — Validates this document against its DTD (internal or external) or XML Schema.
- [`documentXInclude`](documentxinclude.md) — Replaces all XInclude nodes in the document with the nodes referred to.
- [`documentIncludeContentTypeDeclaration`](documentincludecontenttypedeclaration.md) — Includes a content type declaration for HTML or XHTML in the output of the document.
