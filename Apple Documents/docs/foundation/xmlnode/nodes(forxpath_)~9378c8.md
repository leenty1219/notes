---
title: "nodes(forXPath:)"
path: /documentation/foundation/xmlnode/nodes(forxpath:)
url: https://developer.apple.com/documentation/foundation/xmlnode/nodes(forxpath:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# nodes(forXPath:)

*Instance Method*

Returns the nodes resulting from executing an XPath query upon the receiver.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func nodes(forXPath xpath: String) throws -> [XMLNode]
```

## Parameters

- `xpath`: A string that expresses an XPath query.

## Return Value

An array of `NSXMLNode` objects that match the query, or an empty array if there are no matches.

## Discussion

The receiver acts as the context item for the query (”.”).  If you have explicitly added adjacent text nodes as children of an element, you should invoke the `NSXMLElement` method [`normalizeAdjacentTextNodesPreservingCDATA(_:)`](../xmlelement/normalizeadjacenttextnodespreservingcdata(__)~9d9556.md) (with an argument of [`false`](../../swift/false.md)) on the element before applying any XPath queries to it; this method coalesces these text nodes. The same precaution applies if you have processed a document preserving CDATA sections and these sections are adjacent to text nodes.

> **Handling Errors in Swift**
>
>  In Swift, this method returns a nonoptional result and is marked with the `throws` keyword to indicate that it throws an error in cases of failure.
>
> You call this method in a `try` expression and handle any errors in the `catch` clauses of a `do` statement, as described in [Error Handling](https://docs.swift.org/swift-book/LanguageGuide/ErrorHandling.html) in [The Swift Programming Language](https://docs.swift.org/swift-book/) and `About Imported Cocoa Error Parameters`.

## See Also

### Executing Queries

- [`objects(forXQuery:)`](objects(forxquery_)~0aa6e0.md) — Returns the objects resulting from executing an XQuery query upon the receiver.
- [`objects(forXQuery:constants:)`](objects(forxquery_constants_)~13c4a9.md) — Returns the objects resulting from executing an XQuery query upon the receiver.
- [`xPath`](xpath.md) — Returns the XPath expression identifying the receiver’s location in the document tree.
