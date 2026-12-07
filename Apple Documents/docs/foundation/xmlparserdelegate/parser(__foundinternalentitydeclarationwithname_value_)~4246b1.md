---
title: "parser(_:foundInternalEntityDeclarationWithName:value:)"
path: /documentation/foundation/xmlparserdelegate/parser(_:foundinternalentitydeclarationwithname:value:)
url: https://developer.apple.com/documentation/foundation/xmlparserdelegate/parser(_:foundinternalentitydeclarationwithname:value:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# parser(_:foundInternalEntityDeclarationWithName:value:)

*Instance Method*

Sent by a parser object to the delegate when it encounters an internal entity declaration.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func parser(_ parser: XMLParser, foundInternalEntityDeclarationWithName name: String, value: String?)
```

## Parameters

- `parser`: An `NSXMLParser` object parsing XML.
- `name`: A string that is the declared name of an internal entity.
- `value`: A string that is the value of entity `name`.

## See Also

### Handling the DTD

- [`parser(_:foundAttributeDeclarationWithName:forElement:type:defaultValue:)`](parser(__foundattributedeclarationwithname_forelement_type_defaultvalue_)~a53894.md) — Sent by a parser object to its delegate when it encounters a declaration of an attribute that is associated with a specific element.
- [`parser(_:foundElementDeclarationWithName:model:)`](parser(__foundelementdeclarationwithname_model_)~7e9c3e.md) — Sent by a parser object to its delegate when it encounters a declaration of an element with a given model.
- [`parser(_:foundExternalEntityDeclarationWithName:publicID:systemID:)`](parser(__foundexternalentitydeclarationwithname_publicid_systemid_)~a9745a.md) — Sent by a parser object to its delegate when it encounters an external entity declaration.
- [`parser(_:foundUnparsedEntityDeclarationWithName:publicID:systemID:notationName:)`](parser(__foundunparsedentitydeclarationwithname_publicid_systemid_notationname_)~c5828e.md) — Sent by a parser object to its delegate when it encounters an unparsed entity declaration.
- [`parser(_:foundNotationDeclarationWithName:publicID:systemID:)`](parser(__foundnotationdeclarationwithname_publicid_systemid_)~ade028.md) — Sent by a parser object to its delegate when it encounters a notation declaration.
