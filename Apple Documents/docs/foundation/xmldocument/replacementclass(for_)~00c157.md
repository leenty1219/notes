---
title: "replacementClass(for:)"
path: /documentation/foundation/xmldocument/replacementclass(for:)
url: https://developer.apple.com/documentation/foundation/xmldocument/replacementclass(for:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# replacementClass(for:)

*Type Method*

Overridden by subclasses to substitute a custom class for an NSXML class that the parser uses to create node instances.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class func replacementClass(for cls: AnyClass) -> AnyClass
```

## Parameters

- `cls`: A `Class` object identifying an NSXML class that is to be replaced by your custom class.

## Return Value

The substituted class.

## Discussion

For example, if you have a custom subclass of [`XMLElement`](../xmlelement.md) that you want to be used in place of `NSXMLElement`, you would make the following override:

```objc
+ (Class)replacementClassForClass:(Class)currentClass {
    if ( currentClass == [NSXMLElement class] ) {
        return [MyCustomElementClass class];
    }
}
```

This method is invoked before a document is parsed. The substituted class must be a subclass of [`XMLNode`](../xmlnode.md), `NSXMLDocument`, `NSXMLElement`, [`XMLDTD`](../xmldtd.md), or [`XMLDTDNode`](../xmldtdnode.md).

## See Also

### Related Documentation

- [`setRootElement(_:)`](setrootelement(__)~9a1845.md) — Set the root element of the receiver.

### Initializing NSXMLDocument Objects

- [`init(contentsOf:options:)`](init(contentsof_options_)~d45eaa.md) — Initializes and returns an NSXMLDocument object created from the XML or HTML contents of a URL-referenced source
- [`init(data:options:)`](init(data_options_)~d4c873.md) — Initializes and returns an `NSXMLDocument` object created from an [`NSData`](../nsdata.md) object.
- [`init(rootElement:)`](init(rootelement_)~89faa6.md) — Returns an `NSXMLDocument` object initialized with a single child, the root element.
- [`init(xmlString:options:)`](init(xmlstring_options_)-65m2r~506a96.md) — Initializes and returns an `NSXMLDocument` object created from a string containing XML markup text.
