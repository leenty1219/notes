---
title: "init(data:options:)"
path: /documentation/foundation/xmldocument/init(data:options:)
url: https://developer.apple.com/documentation/foundation/xmldocument/init(data:options:)
kind: init
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# init(data:options:)

*Initializer*

Initializes and returns an `NSXMLDocument` object created from an [`NSData`](../nsdata.md) object.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
init(data: Data, options mask: XMLNode.Options = []) throws
```

## Parameters

- `data`: A data object with XML content.
- `mask`: A bit mask for input options. You can specify multiple options by bit-OR’ing them. See Constants for a list of valid input options.

## Return Value

An initialized `NSXMLDocument` object, or  `nil` if initialization fails because of parsing errors or other reasons.

## Discussion

This method is the designated initializer for the `NSXMLDocument` class.

If you specify `NSXMLDocumentTidyXML` as one of the options, NSXMLDocument performs several clean-up operations on the document XML (such as removing leading tabs). It does respect the `xml:space="preserve"` attribute when it attempts to tidy the XML.

> **Handling Errors in Swift**
>
>  In Swift, this API is imported as an initializer and is marked with the `throws` keyword to indicate that it throws an error in cases of failure.
>
> You call this method in a `try` expression and handle any errors in the `catch` clauses of a `do` statement, as described in [Error Handling](https://docs.swift.org/swift-book/LanguageGuide/ErrorHandling.html) in [The Swift Programming Language](https://docs.swift.org/swift-book/) and `About Imported Cocoa Error Parameters`.

## See Also

### Initializing NSXMLDocument Objects

- [`init(contentsOf:options:)`](init(contentsof_options_)~d45eaa.md) — Initializes and returns an NSXMLDocument object created from the XML or HTML contents of a URL-referenced source
- [`init(rootElement:)`](init(rootelement_)~89faa6.md) — Returns an `NSXMLDocument` object initialized with a single child, the root element.
- [`init(xmlString:options:)`](init(xmlstring_options_)-65m2r~506a96.md) — Initializes and returns an `NSXMLDocument` object created from a string containing XML markup text.
- [`replacementClass(for:)`](replacementclass(for_)~00c157.md) — Overridden by subclasses to substitute a custom class for an NSXML class that the parser uses to create node instances.
