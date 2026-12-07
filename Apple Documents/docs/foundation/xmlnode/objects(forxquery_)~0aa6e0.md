---
title: "objects(forXQuery:)"
path: /documentation/foundation/xmlnode/objects(forxquery:)
url: https://developer.apple.com/documentation/foundation/xmlnode/objects(forxquery:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# objects(forXQuery:)

*Instance Method*

Returns the objects resulting from executing an XQuery query upon the receiver.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func objects(forXQuery xquery: String) throws -> [Any]
```

## Parameters

- `xquery`: A string that expresses an XQuery query.

## Discussion

The receiver acts as the context item for the query (”.”).  If the receiver has been changed after parsing to have multiple adjacent text nodes, you should invoke the `NSXMLElement` method [`normalizeAdjacentTextNodesPreservingCDATA(_:)`](../xmlelement/normalizeadjacenttextnodespreservingcdata(__)~9d9556.md) (with an argument of [`false`](../../swift/false.md)) to coalesce the text nodes before querying .This convenience method invokes [`objects(forXQuery:constants:)`](objects(forxquery_constants_)~13c4a9.md) with `nil` for the `constants` dictionary.

> **Handling Errors in Swift**
>
>  In Swift, this method returns a nonoptional result and is marked with the `throws` keyword to indicate that it throws an error in cases of failure.
>
> You call this method in a `try` expression and handle any errors in the `catch` clauses of a `do` statement, as described in [Error Handling](https://docs.swift.org/swift-book/LanguageGuide/ErrorHandling.html) in [The Swift Programming Language](https://docs.swift.org/swift-book/) and `About Imported Cocoa Error Parameters`.

## See Also

### Executing Queries

- [`nodes(forXPath:)`](nodes(forxpath_)~9378c8.md) — Returns the nodes resulting from executing an XPath query upon the receiver.
- [`objects(forXQuery:constants:)`](objects(forxquery_constants_)~13c4a9.md) — Returns the objects resulting from executing an XQuery query upon the receiver.
- [`xPath`](xpath.md) — Returns the XPath expression identifying the receiver’s location in the document tree.
