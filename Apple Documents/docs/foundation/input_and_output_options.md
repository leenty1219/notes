---
title: "Input and Output Options"
path: /documentation/foundation/input_and_output_options
url: https://developer.apple.com/documentation/foundation/input_and_output_options
kind: collectionGroup
module: Foundation
---

# Input and Output Options

*API Collection*

Input and output options specifically intended for `NSXMLDocument` objects.

## Overview

Because `NSXMLDocument` is a subclass of [`XMLNode`](xmlnode.md), you can also use the relevant input and output options described in Constants in the `NSXMLNode` class reference. You can specify input options in the `NSXMLDocument` methods [`init(contentsOf:options:)`](xmldocument/init(contentsof_options_)~d45eaa.md), [`init(data:options:)`](xmldocument/init(data_options_)~d4c873.md), [`init(xmlString:options:)`](xmldocument/init(xmlstring_options_)-65m2r~506a96.md). The [`xmlData(options:)`](xmldocument/xmldata(options_)~8f0d47.md) method takes output options.

## Topics

### Constants

- [`documentTidyHTML`](xmlnode/options/documenttidyhtml.md) — Formats HTML into valid XHTML during processing of the document.
- [`documentTidyXML`](xmlnode/options/documenttidyxml.md) — Changes malformed XML into valid XML during processing of the document.
- [`documentValidate`](xmlnode/options/documentvalidate.md) — Validates this document against its DTD (internal or external) or XML Schema.
- [`documentXInclude`](xmlnode/options/documentxinclude.md) — Replaces all XInclude nodes in the document with the nodes referred to.
- [`documentIncludeContentTypeDeclaration`](xmlnode/options/documentincludecontenttypedeclaration.md) — Includes a content type declaration for HTML or XHTML in the output of the document.

## See Also

### Constants

- [`XMLDocument.ContentKind`](xmldocument/contentkind.md) — Type used to define the kind of document content.
- [Document Content Types](document-content-types.md) — Define document types.
