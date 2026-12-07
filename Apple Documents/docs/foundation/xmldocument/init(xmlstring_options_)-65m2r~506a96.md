---
title: "init(xmlString:options:)"
path: /documentation/foundation/xmldocument/init(xmlstring:options:)-65m2r
url: https://developer.apple.com/documentation/foundation/xmldocument/init(xmlstring:options:)-65m2r
kind: init
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# init(xmlString:options:)

*Initializer*

Initializes and returns an `NSXMLDocument` object created from a string containing XML markup text.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
convenience init(xmlString string: String, options mask: XMLNode.Options = []) throws
```

## Parameters

- `string`: A string object containing XML markup text.
- `mask`: A bit mask for input options. You can specify multiple options by bit-OR’ing them. See Constants for a list of valid input options.

## Return Value

An initialized `NSXMLDocument` object, or `nil` if initialization fails because of parsing errors or other reasons.

## Discussion

The encoding of the document is set to UTF-8.

> **Handling Errors in Swift**
>
>  In Swift, this method returns a nonoptional result and is marked with the `throws` keyword to indicate that it throws an error in cases of failure.
>
> You call this method in a `try` expression and handle any errors in the `catch` clauses of a `do` statement, as described in [Error Handling](https://docs.swift.org/swift-book/LanguageGuide/ErrorHandling.html) in [The Swift Programming Language](https://docs.swift.org/swift-book/) and `About Imported Cocoa Error Parameters`.

## See Also

### Initializing NSXMLDocument Objects

- [`init(contentsOf:options:)`](init(contentsof_options_)~d45eaa.md) — Initializes and returns an NSXMLDocument object created from the XML or HTML contents of a URL-referenced source
- [`init(data:options:)`](init(data_options_)~d4c873.md) — Initializes and returns an `NSXMLDocument` object created from an [`NSData`](../nsdata.md) object.
- [`init(rootElement:)`](init(rootelement_)~89faa6.md) — Returns an `NSXMLDocument` object initialized with a single child, the root element.
- [`replacementClass(for:)`](replacementclass(for_)~00c157.md) — Overridden by subclasses to substitute a custom class for an NSXML class that the parser uses to create node instances.
