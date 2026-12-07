---
title: "parser(_:didStartElement:namespaceURI:qualifiedName:attributes:)"
path: /documentation/foundation/xmlparserdelegate/parser(_:didstartelement:namespaceuri:qualifiedname:attributes:)
url: https://developer.apple.com/documentation/foundation/xmlparserdelegate/parser(_:didstartelement:namespaceuri:qualifiedname:attributes:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# parser(_:didStartElement:namespaceURI:qualifiedName:attributes:)

*Instance Method*

Sent by a parser object to its delegate when it encounters a start tag for a given element.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func parser(_ parser: XMLParser, didStartElement elementName: String, namespaceURI: String?, qualifiedName qName: String?, attributes attributeDict: [String : String] = [:])
```

## Parameters

- `parser`: A parser object.
- `elementName`: A string that is the name of an element (in its start tag).
- `namespaceURI`: If namespace processing is turned on, contains the URI for the current namespace as a string object.
- `qName`: If namespace processing is turned on, contains the qualified name for the current namespace as a string object.
- `attributeDict`: A dictionary that contains any attributes associated with the element. Keys are the names of attributes, and values are attribute values.

## See Also

### Related Documentation

- [`shouldProcessNamespaces`](../xmlparser/shouldprocessnamespaces.md) — A Boolean value that determines whether the parser reports the namespaces and qualified names of elements.

### Handling XML

- [`parserDidStartDocument(_:)`](parserdidstartdocument(__)~d36d36.md) — Sent by the parser object to the delegate when it begins parsing a document.
- [`parserDidEndDocument(_:)`](parserdidenddocument(__)~c348f1.md) — Sent by the parser object to the delegate when it has successfully completed parsing.
- [`parser(_:didEndElement:namespaceURI:qualifiedName:)`](parser(__didendelement_namespaceuri_qualifiedname_)~000901.md) — Sent by a parser object to its delegate when it encounters an end tag for a specific element.
- [`parser(_:didStartMappingPrefix:toURI:)`](parser(__didstartmappingprefix_touri_)~aa85d2.md) — Sent by a parser object to its delegate the first time it encounters a given namespace prefix, which is mapped to a URI.
- [`parser(_:didEndMappingPrefix:)`](parser(__didendmappingprefix_)~b83f84.md) — Sent by a parser object to its delegate when a given namespace prefix goes out of scope.
- [`parser(_:resolveExternalEntityName:systemID:)`](parser(__resolveexternalentityname_systemid_)~261fbf.md) — Sent by a parser object to its delegate when it encounters a given external entity with a specific system ID.
- [`parser(_:parseErrorOccurred:)`](parser(__parseerroroccurred_)~1564d1.md) — Sent by a parser object to its delegate when it encounters a fatal error.
- [`parser(_:validationErrorOccurred:)`](parser(__validationerroroccurred_)~e43abf.md) — Sent by a parser object to its delegate when it encounters a fatal validation error. `NSXMLParser` currently does not invoke this method and does not perform validation.
- [`parser(_:foundCharacters:)`](parser(__foundcharacters_)~4f5ead.md) — Sent by a parser object to provide its delegate with a string representing all or part of the characters of the current element.
- [`parser(_:foundIgnorableWhitespace:)`](parser(__foundignorablewhitespace_)~0e0596.md) — Reported by a parser object to provide its delegate with a string representing all or part of the ignorable whitespace characters of the current element.
- [`parser(_:foundProcessingInstructionWithTarget:data:)`](parser(__foundprocessinginstructionwithtarget_data_)~4fa4c1.md) — Sent by a parser object to its delegate when it encounters a processing instruction.
- [`parser(_:foundComment:)`](parser(__foundcomment_)~c1d55a.md) — Sent by a parser object to its delegate when it encounters a comment in the XML.
- [`parser(_:foundCDATA:)`](parser(__foundcdata_)~239e05.md) — Sent by a parser object to its delegate when it encounters a CDATA block.
