---
title: "init(name:stringValue:)"
path: /documentation/foundation/xmlelement/init(name:stringvalue:)
url: https://developer.apple.com/documentation/foundation/xmlelement/init(name:stringvalue:)
kind: init
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# init(name:stringValue:)

*Initializer*

Returns an `NSXMLElement` object initialized with a specified name and a single text-node child containing a specified value.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
convenience init(name: String, stringValue string: String?)
```

## Parameters

- `name`: A string specifying the name of the element.
- `string`: The string value of the receiver’s text node.

## Return Value

The initialized `NSXMLElement` object or `nil` if initialization did not succeed.

## Discussion

The string representation of this object is `<``name``>``string``</``name``>`.

## See Also

### Initializing NSXMLElement Objects

- [`init(name:)`](init(name_)~532708.md) — Returns an `NSXMLElement` object initialized with the specified name.
- [`init(name:uri:)`](init(name_uri_)-1r286~bb5a53.md) — Returns an `NSXMLElement` object initialized with the specified name and URI.
- [`init(xmlString:)`](init(xmlstring_)-7vkg7~8e82f6.md) — Returns an `NSXMLElement` object created from a specified string containing XML markup.
- [`init(kind:options:)`](init(kind_options_)~12436b.md)
