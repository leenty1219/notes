---
title: "xPath"
path: /documentation/foundation/xmlnode/xpath
url: https://developer.apple.com/documentation/foundation/xmlnode/xpath
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# xPath

*Instance Property*

Returns the XPath expression identifying the receiver’s location in the document tree.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var xPath: String? { get }
```

## Discussion

For example, this method might return a string such as “foo/bar[2]/baz”. The result of this method can be used directly in the [`nodes(forXPath:)`](nodes(forxpath_)~9378c8.md) and [`objects(forXQuery:constants:)`](objects(forxquery_constants_)~13c4a9.md) methods.

## See Also

### Executing Queries

- [`nodes(forXPath:)`](nodes(forxpath_)~9378c8.md) — Returns the nodes resulting from executing an XPath query upon the receiver.
- [`objects(forXQuery:)`](objects(forxquery_)~0aa6e0.md) — Returns the objects resulting from executing an XQuery query upon the receiver.
- [`objects(forXQuery:constants:)`](objects(forxquery_constants_)~13c4a9.md) — Returns the objects resulting from executing an XQuery query upon the receiver.
