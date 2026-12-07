---
title: "prefix"
path: /documentation/foundation/xmlnode/prefix
url: https://developer.apple.com/documentation/foundation/xmlnode/prefix
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# prefix

*Instance Property*

Returns the prefix of the receiver’s name.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var prefix: String? { get }
```

## Return Value

A string containing the receiver’s prefix. This method returns an empty string if the receiver’s name is not qualified by a namespace.

## Discussion

The prefix is the part of a namespace-qualified name that precedes the colon. For example, “acme” is the prefix in the qualified name “acme:chapter”.

## See Also

### Managing Namespaces

- [`localName`](localname.md) — Returns the local name of the receiver.
- [`localName(forName:)`](localname(forname_)~95c98e.md) — Returns the local name from the specified qualified name.
- [`prefix(forName:)`](prefix(forname_)~035812.md) — Returns the prefix from the specified qualified name.
