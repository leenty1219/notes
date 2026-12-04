---
title: "parser(_:foundElementDeclarationWithName:model:)"
path: /documentation/foundation/xmlparserdelegate/parser(_:foundelementdeclarationwithname:model:)
url: https://developer.apple.com/documentation/foundation/xmlparserdelegate/parser(_:foundelementdeclarationwithname:model:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# parser(_:foundElementDeclarationWithName:model:)

*Instance Method*

Sent by a parser object to its delegate when it encounters a declaration of an element with a given model.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func parser(_ parser: XMLParser, foundElementDeclarationWithName elementName: String, model: String)
```

## Parameters

- `parser`: An `NSXMLParser` object parsing XML.
- `elementName`: A string that is the name of an element.
- `model`: A string that specifies a model for `elementName`.

## See Also

### Related Documentation

- [`parser(_:didStartElement:namespaceURI:qualifiedName:attributes:)`](parser(__didstartelement_namespaceuri_qualifiedname_attributes_)~26c8f2.md) — Sent by a parser object to its delegate when it encounters a start tag for a given element.

### Handling the DTD

- [`parser(_:foundAttributeDeclarationWithName:forElement:type:defaultValue:)`](parser(__foundattributedeclarationwithname_forelement_type_defaultvalue_)~a53894.md) — Sent by a parser object to its delegate when it encounters a declaration of an attribute that is associated with a specific element.
- [`parser(_:foundExternalEntityDeclarationWithName:publicID:systemID:)`](parser(__foundexternalentitydeclarationwithname_publicid_systemid_)~a9745a.md) — Sent by a parser object to its delegate when it encounters an external entity declaration.
- [`parser(_:foundInternalEntityDeclarationWithName:value:)`](parser(__foundinternalentitydeclarationwithname_value_)~4246b1.md) — Sent by a parser object to the delegate when it encounters an internal entity declaration.
- [`parser(_:foundUnparsedEntityDeclarationWithName:publicID:systemID:notationName:)`](parser(__foundunparsedentitydeclarationwithname_publicid_systemid_notationname_)~c5828e.md) — Sent by a parser object to its delegate when it encounters an unparsed entity declaration.
- [`parser(_:foundNotationDeclarationWithName:publicID:systemID:)`](parser(__foundnotationdeclarationwithname_publicid_systemid_)~ade028.md) — Sent by a parser object to its delegate when it encounters a notation declaration.
