---
title: "init(name:)"
path: /documentation/foundation/xmlelement/init(name:)
url: https://developer.apple.com/documentation/foundation/xmlelement/init(name:)
kind: init
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# init(name:)

*Initializer*

Returns an `NSXMLElement` object initialized with the specified name.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
convenience init(name: String)
```

## Parameters

- `name`: A string specifying the name of the element.

## Return Value

The initialized `NSXMLElement` object or `nil` if initialization did not succeed.

## Discussion

The XML string representation of this object is `<``name``></``name``>`. This method invokes [`init(name:uri:)`](init(name_uri_)-1r286~bb5a53.md) with the URI parameter set to `nil`.

## See Also

### Related Documentation

- [Tree-Based XML Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/NSXML_Concepts/NSXML.html#//apple_ref/doc/uid/TP40001269)

### Initializing NSXMLElement Objects

- [`init(name:stringValue:)`](init(name_stringvalue_)~83b98d.md) — Returns an `NSXMLElement` object initialized with a specified name and a single text-node child containing a specified value.
- [`init(name:uri:)`](init(name_uri_)-1r286~bb5a53.md) — Returns an `NSXMLElement` object initialized with the specified name and URI.
- [`init(xmlString:)`](init(xmlstring_)-7vkg7~8e82f6.md) — Returns an `NSXMLElement` object created from a specified string containing XML markup.
- [`init(kind:options:)`](init(kind_options_)~12436b.md)
