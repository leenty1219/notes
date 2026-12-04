---
title: "parser(_:foundUnparsedEntityDeclarationWithName:publicID:systemID:notationName:)"
path: /documentation/foundation/xmlparserdelegate/parser(_:foundunparsedentitydeclarationwithname:publicid:systemid:notationname:)
url: https://developer.apple.com/documentation/foundation/xmlparserdelegate/parser(_:foundunparsedentitydeclarationwithname:publicid:systemid:notationname:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# parser(_:foundUnparsedEntityDeclarationWithName:publicID:systemID:notationName:)

*Instance Method*

Sent by a parser object to its delegate when it encounters an unparsed entity declaration.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func parser(_ parser: XMLParser, foundUnparsedEntityDeclarationWithName name: String, publicID: String?, systemID: String?, notationName: String?)
```

## Parameters

- `parser`: An `NSXMLParser` object parsing XML.
- `name`: A string that is the name of the unparsed entity in the declaration.
- `publicID`: A string specifying the public ID associated with the entity `name`.
- `systemID`: A string specifying the system ID associated with the entity `name`.
- `notationName`: A string specifying a notation of the declaration of entity `name`.

## See Also

### Related Documentation

- [`parser(_:resolveExternalEntityName:systemID:)`](parser(__resolveexternalentityname_systemid_)~261fbf.md) — Sent by a parser object to its delegate when it encounters a given external entity with a specific system ID.

### Handling the DTD

- [`parser(_:foundAttributeDeclarationWithName:forElement:type:defaultValue:)`](parser(__foundattributedeclarationwithname_forelement_type_defaultvalue_)~a53894.md) — Sent by a parser object to its delegate when it encounters a declaration of an attribute that is associated with a specific element.
- [`parser(_:foundElementDeclarationWithName:model:)`](parser(__foundelementdeclarationwithname_model_)~7e9c3e.md) — Sent by a parser object to its delegate when it encounters a declaration of an element with a given model.
- [`parser(_:foundExternalEntityDeclarationWithName:publicID:systemID:)`](parser(__foundexternalentitydeclarationwithname_publicid_systemid_)~a9745a.md) — Sent by a parser object to its delegate when it encounters an external entity declaration.
- [`parser(_:foundInternalEntityDeclarationWithName:value:)`](parser(__foundinternalentitydeclarationwithname_value_)~4246b1.md) — Sent by a parser object to the delegate when it encounters an internal entity declaration.
- [`parser(_:foundNotationDeclarationWithName:publicID:systemID:)`](parser(__foundnotationdeclarationwithname_publicid_systemid_)~ade028.md) — Sent by a parser object to its delegate when it encounters a notation declaration.
