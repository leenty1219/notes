---
title: "init(name:uri:)"
path: /documentation/foundation/xmlelement/init(name:uri:)-1r286
url: https://developer.apple.com/documentation/foundation/xmlelement/init(name:uri:)-1r286
kind: init
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# init(name:uri:)

*Initializer*

Returns an `NSXMLElement` object initialized with the specified name and URI.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
init(name: String, uri URI: String?)
```

## Parameters

- `name`: A string that specifies the qualified name of the element.
- `URI`: A string that specifies the namespace URI associated with the element.

## Return Value

The initialized `NSXMLElement` object or `nil` if initialization did not succeed.

## Discussion

You can look up the namespace prefix for this element node based on its URI using [`resolvePrefix(forNamespaceURI:)`](resolveprefix(fornamespaceuri_)~2ecd6d.md).  This method is the primary initializer for the `NSXMLElement` class.

## See Also

### Initializing NSXMLElement Objects

- [`init(name:)`](init(name_)~532708.md) — Returns an `NSXMLElement` object initialized with the specified name.
- [`init(name:stringValue:)`](init(name_stringvalue_)~83b98d.md) — Returns an `NSXMLElement` object initialized with a specified name and a single text-node child containing a specified value.
- [`init(xmlString:)`](init(xmlstring_)-7vkg7~8e82f6.md) — Returns an `NSXMLElement` object created from a specified string containing XML markup.
- [`init(kind:options:)`](init(kind_options_)~12436b.md)
