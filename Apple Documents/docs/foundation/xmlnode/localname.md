---
title: "localName"
path: /documentation/foundation/xmlnode/localname
url: https://developer.apple.com/documentation/foundation/xmlnode/localname
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# localName

*Instance Property*

Returns the local name of the receiver.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var localName: String? { get }
```

## Return Value

A string containing the local name of the receiver.

## Discussion

The local name is the part of a node name that follows a namespace-qualifying colon or the full name if there is no colon. For example, “chapter” is the local name in the qualified name “acme:chapter”.

## See Also

### Managing Namespaces

- [`localName(forName:)`](localname(forname_)~95c98e.md) — Returns the local name from the specified qualified name.
- [`prefix`](prefix.md) — Returns the prefix of the receiver’s name.
- [`prefix(forName:)`](prefix(forname_)~035812.md) — Returns the prefix from the specified qualified name.
