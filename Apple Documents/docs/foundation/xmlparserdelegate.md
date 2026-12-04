---
title: "XMLParserDelegate"
path: /documentation/foundation/xmlparserdelegate
url: https://developer.apple.com/documentation/foundation/xmlparserdelegate
kind: protocol
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# XMLParserDelegate

*Protocol*

The interface an XML parser uses to inform its delegate about the content of the parsed document.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
protocol XMLParserDelegate : NSObjectProtocol
```

## Topics

### Handling XML

- [`parserDidStartDocument(_:)`](xmlparserdelegate/parserdidstartdocument(__)~d36d36.md) — Sent by the parser object to the delegate when it begins parsing a document.
- [`parserDidEndDocument(_:)`](xmlparserdelegate/parserdidenddocument(__)~c348f1.md) — Sent by the parser object to the delegate when it has successfully completed parsing.
- [`parser(_:didStartElement:namespaceURI:qualifiedName:attributes:)`](xmlparserdelegate/parser(__didstartelement_namespaceuri_qualifiedname_attributes_)~26c8f2.md) — Sent by a parser object to its delegate when it encounters a start tag for a given element.
- [`parser(_:didEndElement:namespaceURI:qualifiedName:)`](xmlparserdelegate/parser(__didendelement_namespaceuri_qualifiedname_)~000901.md) — Sent by a parser object to its delegate when it encounters an end tag for a specific element.
- [`parser(_:didStartMappingPrefix:toURI:)`](xmlparserdelegate/parser(__didstartmappingprefix_touri_)~aa85d2.md) — Sent by a parser object to its delegate the first time it encounters a given namespace prefix, which is mapped to a URI.
- [`parser(_:didEndMappingPrefix:)`](xmlparserdelegate/parser(__didendmappingprefix_)~b83f84.md) — Sent by a parser object to its delegate when a given namespace prefix goes out of scope.
- [`parser(_:resolveExternalEntityName:systemID:)`](xmlparserdelegate/parser(__resolveexternalentityname_systemid_)~261fbf.md) — Sent by a parser object to its delegate when it encounters a given external entity with a specific system ID.
- [`parser(_:parseErrorOccurred:)`](xmlparserdelegate/parser(__parseerroroccurred_)~1564d1.md) — Sent by a parser object to its delegate when it encounters a fatal error.
- [`parser(_:validationErrorOccurred:)`](xmlparserdelegate/parser(__validationerroroccurred_)~e43abf.md) — Sent by a parser object to its delegate when it encounters a fatal validation error. `NSXMLParser` currently does not invoke this method and does not perform validation.
- [`parser(_:foundCharacters:)`](xmlparserdelegate/parser(__foundcharacters_)~4f5ead.md) — Sent by a parser object to provide its delegate with a string representing all or part of the characters of the current element.
- [`parser(_:foundIgnorableWhitespace:)`](xmlparserdelegate/parser(__foundignorablewhitespace_)~0e0596.md) — Reported by a parser object to provide its delegate with a string representing all or part of the ignorable whitespace characters of the current element.
- [`parser(_:foundProcessingInstructionWithTarget:data:)`](xmlparserdelegate/parser(__foundprocessinginstructionwithtarget_data_)~4fa4c1.md) — Sent by a parser object to its delegate when it encounters a processing instruction.
- [`parser(_:foundComment:)`](xmlparserdelegate/parser(__foundcomment_)~c1d55a.md) — Sent by a parser object to its delegate when it encounters a comment in the XML.
- [`parser(_:foundCDATA:)`](xmlparserdelegate/parser(__foundcdata_)~239e05.md) — Sent by a parser object to its delegate when it encounters a CDATA block.

### Handling the DTD

- [`parser(_:foundAttributeDeclarationWithName:forElement:type:defaultValue:)`](xmlparserdelegate/parser(__foundattributedeclarationwithname_forelement_type_defaultvalue_)~a53894.md) — Sent by a parser object to its delegate when it encounters a declaration of an attribute that is associated with a specific element.
- [`parser(_:foundElementDeclarationWithName:model:)`](xmlparserdelegate/parser(__foundelementdeclarationwithname_model_)~7e9c3e.md) — Sent by a parser object to its delegate when it encounters a declaration of an element with a given model.
- [`parser(_:foundExternalEntityDeclarationWithName:publicID:systemID:)`](xmlparserdelegate/parser(__foundexternalentitydeclarationwithname_publicid_systemid_)~a9745a.md) — Sent by a parser object to its delegate when it encounters an external entity declaration.
- [`parser(_:foundInternalEntityDeclarationWithName:value:)`](xmlparserdelegate/parser(__foundinternalentitydeclarationwithname_value_)~4246b1.md) — Sent by a parser object to the delegate when it encounters an internal entity declaration.
- [`parser(_:foundUnparsedEntityDeclarationWithName:publicID:systemID:notationName:)`](xmlparserdelegate/parser(__foundunparsedentitydeclarationwithname_publicid_systemid_notationname_)~c5828e.md) — Sent by a parser object to its delegate when it encounters an unparsed entity declaration.
- [`parser(_:foundNotationDeclarationWithName:publicID:systemID:)`](xmlparserdelegate/parser(__foundnotationdeclarationwithname_publicid_systemid_)~ade028.md) — Sent by a parser object to its delegate when it encounters a notation declaration.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Event-Based Processing

- [`XMLParser`](xmlparser.md) — An event driven parser of XML documents (including DTD declarations).
