---
title: "parser(_:resolveExternalEntityName:systemID:)"
path: /documentation/foundation/xmlparserdelegate/parser(_:resolveexternalentityname:systemid:)
url: https://developer.apple.com/documentation/foundation/xmlparserdelegate/parser(_:resolveexternalentityname:systemid:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# parser(_:resolveExternalEntityName:systemID:)

*Instance Method*

Sent by a parser object to its delegate when it encounters a given external entity with a specific system ID.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func parser(_ parser: XMLParser, resolveExternalEntityName name: String, systemID: String?) -> Data?
```

## Parameters

- `parser`: A parser object.
- `name`: A string that specifies the external name of an entity.
- `systemID`: A string that specifies the system ID for the external entity.

## Return Value

An [`NSData`](../nsdata.md) object that contains the resolution of the given external entity.

## Discussion

The delegate can resolve the external entity (for example, locating and reading an externally declared DTD) and provide the result to the parser object as an `NSData` object.

## See Also

### Related Documentation

- [`parser(_:foundExternalEntityDeclarationWithName:publicID:systemID:)`](parser(__foundexternalentitydeclarationwithname_publicid_systemid_)~a9745a.md) — Sent by a parser object to its delegate when it encounters an external entity declaration.
- [`parser(_:foundUnparsedEntityDeclarationWithName:publicID:systemID:notationName:)`](parser(__foundunparsedentitydeclarationwithname_publicid_systemid_notationname_)~c5828e.md) — Sent by a parser object to its delegate when it encounters an unparsed entity declaration.

### Handling XML

- [`parserDidStartDocument(_:)`](parserdidstartdocument(__)~d36d36.md) — Sent by the parser object to the delegate when it begins parsing a document.
- [`parserDidEndDocument(_:)`](parserdidenddocument(__)~c348f1.md) — Sent by the parser object to the delegate when it has successfully completed parsing.
- [`parser(_:didStartElement:namespaceURI:qualifiedName:attributes:)`](parser(__didstartelement_namespaceuri_qualifiedname_attributes_)~26c8f2.md) — Sent by a parser object to its delegate when it encounters a start tag for a given element.
- [`parser(_:didEndElement:namespaceURI:qualifiedName:)`](parser(__didendelement_namespaceuri_qualifiedname_)~000901.md) — Sent by a parser object to its delegate when it encounters an end tag for a specific element.
- [`parser(_:didStartMappingPrefix:toURI:)`](parser(__didstartmappingprefix_touri_)~aa85d2.md) — Sent by a parser object to its delegate the first time it encounters a given namespace prefix, which is mapped to a URI.
- [`parser(_:didEndMappingPrefix:)`](parser(__didendmappingprefix_)~b83f84.md) — Sent by a parser object to its delegate when a given namespace prefix goes out of scope.
- [`parser(_:parseErrorOccurred:)`](parser(__parseerroroccurred_)~1564d1.md) — Sent by a parser object to its delegate when it encounters a fatal error.
- [`parser(_:validationErrorOccurred:)`](parser(__validationerroroccurred_)~e43abf.md) — Sent by a parser object to its delegate when it encounters a fatal validation error. `NSXMLParser` currently does not invoke this method and does not perform validation.
- [`parser(_:foundCharacters:)`](parser(__foundcharacters_)~4f5ead.md) — Sent by a parser object to provide its delegate with a string representing all or part of the characters of the current element.
- [`parser(_:foundIgnorableWhitespace:)`](parser(__foundignorablewhitespace_)~0e0596.md) — Reported by a parser object to provide its delegate with a string representing all or part of the ignorable whitespace characters of the current element.
- [`parser(_:foundProcessingInstructionWithTarget:data:)`](parser(__foundprocessinginstructionwithtarget_data_)~4fa4c1.md) — Sent by a parser object to its delegate when it encounters a processing instruction.
- [`parser(_:foundComment:)`](parser(__foundcomment_)~c1d55a.md) — Sent by a parser object to its delegate when it encounters a comment in the XML.
- [`parser(_:foundCDATA:)`](parser(__foundcdata_)~239e05.md) — Sent by a parser object to its delegate when it encounters a CDATA block.
