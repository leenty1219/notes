---
title: "XMLNode.Options"
path: /documentation/foundation/xmlnode/options
url: https://developer.apple.com/documentation/foundation/xmlnode/options
kind: struct
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# XMLNode.Options

*Structure*

These constants are input and output options for all `NSXMLNode` objects (unless otherwise indicated), including [`XMLDocument`](../xmldocument.md) objects. You can specify these options in the `NSXMLNode` methods [`init(kind:options:)`](init(kind_options_)~12436b.md) and [`xmlString(options:)`](xmlstring(options_)~345bc7.md).

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
struct Options
```

## Overview

The options with “Preserve” in their names are applicable only when external sources of XML are parsed; they have no effect on node objects that are programmatically created. Other options are used in initialization and output methods of `NSXMLDocument`; see the [`XMLDocument`](../xmldocument.md) reference documentation for details.

## Topics

### Constants

- [`documentIncludeContentTypeDeclaration`](options/documentincludecontenttypedeclaration.md) — Includes a content type declaration for HTML or XHTML in the output of the document.
- [`documentTidyHTML`](options/documenttidyhtml.md) — Formats HTML into valid XHTML during processing of the document.
- [`documentTidyXML`](options/documenttidyxml.md) — Changes malformed XML into valid XML during processing of the document.
- [`documentValidate`](options/documentvalidate.md) — Validates this document against its DTD (internal or external) or XML Schema.
- [`documentXInclude`](options/documentxinclude.md) — Replaces all XInclude nodes in the document with the nodes referred to.
- [`nodeCompactEmptyElement`](options/nodecompactemptyelement.md) — Requests that an element should be contracted when empty; for example, `<flag/>`.
- [`nodeExpandEmptyElement`](options/nodeexpandemptyelement.md) — Requests that an element should be expanded when empty; for example, `<flag></flag>`. This is the default.
- [`nodeIsCDATA`](options/nodeiscdata.md) — Specifies that a text node contains and is written out as a CDATA section.
- [`nodeLoadExternalEntitiesAlways`](options/nodeloadexternalentitiesalways.md) — Requests that external entities are always loaded.
- [`nodeLoadExternalEntitiesNever`](options/nodeloadexternalentitiesnever.md) — Requests that external entities are never loaded.
- [`nodeLoadExternalEntitiesSameOriginOnly`](options/nodeloadexternalentitiessameoriginonly.md) — Requests that external entities are always loaded and only applies when a URL has been provided.
- [`nodeNeverEscapeContents`](options/nodeneverescapecontents.md)
- [`nodePreserveAll`](options/nodepreserveall.md)
- [`nodePreserveAttributeOrder`](options/nodepreserveattributeorder.md) — Requests that NSXMLNode preserve the order of attributes as in the source XML.
- [`nodePreserveCDATA`](options/nodepreservecdata.md) — Requests that NSXMLNode preserve CDATA blocks where defined in the input XML.
- [`nodePreserveCharacterReferences`](options/nodepreservecharacterreferences.md) — Specifies that character references (`&#`*nnn*`;`) should not be resolved for XML output of this node.
- [`nodePreserveDTD`](options/nodepreservedtd.md) — Specifies that declarations in a DTD should be preserved until it the DTD is modified. For example, parameter entities are by default expanded; with this option, they are written out as they originally occur in the DTD.
- [`nodePreserveEmptyElements`](options/nodepreserveemptyelements.md) — Specifies that empty elements in the input XML be preserved in their contracted or expanded form.
- [`nodePreserveEntities`](options/nodepreserveentities.md) — Specifies that entities (`&`*xyz*`;`) should not be resolved for XML output of this node.
- [`nodePreserveNamespaceOrder`](options/nodepreservenamespaceorder.md) — Requests NSXML to preserve the order of namespace URI definitions as in the source XML.
- [`nodePreservePrefixes`](options/nodepreserveprefixes.md) — Requests NSXMLNode not to choose prefixes based on the closest namespace URI definition.
- [`nodePreserveQuotes`](options/nodepreservequotes.md) — Specifies that the quoting style used in the input XML (single or double quotes) be preserved.
- [`nodePreserveWhitespace`](options/nodepreservewhitespace.md) — Requests NSXMLNode to preserve whitespace characters (such as tabs and carriage returns) in the XML source that are not part of node content.
- [`nodePrettyPrint`](options/nodeprettyprint.md) — Print this node with extra space for readability. (Output)
- [`nodePromoteSignificantWhitespace`](options/nodepromotesignificantwhitespace.md)
- [`nodeUseDoubleQuotes`](options/nodeusedoublequotes.md) — Requests that NSXML use double quotes for the value of an attribute or namespace node. This is the default.
- [`nodeUseSingleQuotes`](options/nodeusesinglequotes.md) — Requests that NSXML use single quotes for the value of an attribute or namespace node.

### Initializers

- [`init(rawValue:)`](options/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Constants

- [`XMLNode.Kind`](kind-swift.enum.md) — `NSXMLNode` declares the following constants of type NSXMLNodeKind for specifying a node’s kind in the initializer methods [`init(kind:)`](init(kind_)~412385.md) and [`init(kind:options:)`](init(kind_options_)~12436b.md):
