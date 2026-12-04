---
title: "localName(forName:)"
path: /documentation/foundation/xmlnode/localname(forname:)
url: https://developer.apple.com/documentation/foundation/xmlnode/localname(forname:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# localName(forName:)

*Type Method*

Returns the local name from the specified qualified name.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class func localName(forName name: String) -> String
```

## Parameters

- `name`: A string that is a qualified name.

## Discussion

For example, if the qualified name is “bst:title”, this method returns “title”.

## See Also

### Related Documentation

- [`predefinedNamespace(forPrefix:)`](predefinednamespace(forprefix_)~7b5c3e.md) — Returns an `NSXMLNode` object representing one of the predefined namespaces with the specified prefix.

### Managing Namespaces

- [`localName`](localname.md) — Returns the local name of the receiver.
- [`prefix`](prefix.md) — Returns the prefix of the receiver’s name.
- [`prefix(forName:)`](prefix(forname_)~035812.md) — Returns the prefix from the specified qualified name.
